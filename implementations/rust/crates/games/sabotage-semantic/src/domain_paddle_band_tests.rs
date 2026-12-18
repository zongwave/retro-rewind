//! 【P137a】the paddle behind the restart latch, measured on the board.
//!
//! P134a derived [`sabotage_domain::restart_late_entry`]'s `A` from the domain's own state
//! and *reasoned* that it is the **second** of the tail's two calibration readings,
//! because the reload tail at `$4094-$40A9` writes `paddle_num ← 0`, reads, writes
//! `paddle_num ← 1`, reads. P136a turned the pair into a pin for the opening. Both
//! stayed one notch short of a measurement: every ride in the repo parks both paddles
//! (`set_paddle(i, 0.0)`), so the two readings were always the same byte and no board
//! could ever have told them apart. [`sabotage_domain::read_paddle_value`] had the same
//! hole from the other side — it had only ever been compared with the board at a count
//! of `0`.
//!
//! This module moves a paddle and asks the board.
//!
//! ```text
//! booted key loop → set_paddle(port, v) → steer → stop at $40DD mid-restart-frame
//!                                        → run the frame out to MAIN
//! ```
//!
//! Four things the board then says out loud, in [`the_paddle_behind_the_restart_latch`]:
//!
//! 1. **the bus's timing model does reach the game's counter.** `$C064` answers high
//!    while `accesses - trigger < port × PADDLE_SCALE` (2,756 bus accesses at full
//!    travel), and the game's own busy-wait at `$421C` turns that into the `Y` count the
//!    normalizer eats. So the caveat [`crate::SemanticMachine::device_readings`] carries
//!    — "a moved paddle needs the front end's timing model" — is wrong as written: the
//!    model is in the bus. What is genuinely missing between frames is different, and the
//!    assert stays for the reason restated there.
//! 2. **the tail reads port 0 first and port 1 second**, in that order, on every band:
//!    stopped at `$4225` with the fused layer off, `X` (`$42DE`, which is also the port
//!    index `$C064,X`) walks `0, 1`.
//! 3. **`A` at `$40DD` carries the second reading, and only the second.** Move port 0
//!    hard over (count 150, which the normalizer turns into `$17`) and `A` still reads
//!    the resting `$34`; move port 1 and `A` follows it down to `$04`. That is the
//!    ordering claim P134a could only reason about, and it is not vacuous — the first-port
//!    band is exactly the case where "second" and "first" differ.
//! 4. **`read_paddle_value` is the board's arithmetic, not just a plausible copy of it.**
//!    On every band `A == read_paddle_value(count₁)` for a count that is not `0`
//!    (25 / 75 / 150 / 225 / 255), including both clamps: the dead band under `$24` counts
//!    that still reads `$34`, and the `$30` clamp the top of the travel saturates into.
//!
//! The byte that byte becomes is compared too: at the frame boundary the board leaves
//! `$42DB` = that same `A`, and a domain handed the board's own two counts derives the
//! same [`sabotage_domain::DomainSnapshot::bomb_drop_counter`] with
//! [`sabotage_domain::DomainSnapshot::difficulty`] still 0.
//!
//! What this does **not** prove:
//!
//! * that the counts are a real Apple's. 250 counts per unit of port travel is this
//!   emulator's `PADDLE_SCALE` over the loop's instruction cost, and the numbers are
//!   quoted only to pin *this* board. What carries over is what the 6502 does with a
//!   count once it has one — items 2 to 4 are emulator-independent in that narrow sense.
//! * that a moved paddle shows up on the screen. The opening frame's whole 8 KiB page is
//!   **byte-identical across the entire port travel** (measured, 8,192 compared bytes per
//!   band), because `$42DB` only spends itself when the first bomber is picked ~284 ticks
//!   later. Like P135a's latch probe, this is a state-axis witness and a page differential
//!   cannot see it.
//! * that the game *steers* with a moved paddle — see the P138a section below for how
//!   far that got, and where it still stops.
//! * anything about the paddle buttons (`$C061`/`$C062`) or the keyboard half of the
//!   latch.
//!
//! ## 【P138a】the same opening, one frame long, with the port moved
//!
//! P137a stopped at the latch. This module's second witness,
//! [`the_opening_frame_holds_with_a_moved_paddle`], rides the whole opening frame with a
//! moved port and compares **everything**: every field of the snapshot through
//! [`crate::domain_tick_frame_tests::diff_fields`] and the whole 8,192-byte HIRES page —
//! the ledger's first full-frame contract on an input corpus that is not at rest. Three
//! readings come out of it:
//!
//! 1. **the first frame body reads the port a third time**, and its count is the same
//!    number the calibration of that port produced (150 after 150, 75 after 75 — this
//!    emulator's count has no jitter, so a port position has one count). The call is made
//!    with `$42DE = 1`, i.e. the tail leaves the paddle index on port 1 and the frame
//!    body picks up where it stopped.
//! 2. **one count per frame is exactly the right shape for `GunInput`.** P137a had to
//!    explain why [`crate::SemanticMachine::device_readings`] cannot name a moved count by
//!    pointing out that one frame makes two calls with two port indices — which is true of
//!    the *restart* frame, whose tail calibrates both ports. The frame *body* makes
//!    exactly one call, so [`sabotage_domain::machine_shape::GunInput::paddle_count`] handed that one
//!    number is enough to author the frame: on all five bands the domain's snapshot and
//!    the board's agree field for field, and the page agrees byte for byte. The restart's
//!    calibration pair rides separately, on
//!    [`sabotage_domain::machine_shape::RestartInput::paddle_counts`] — the seam between the two inputs
//!    is not a compromise, it is the machine's own split.
//! 3. **a moved port does not steer the gun on the opening frame.** `paddle_sel_flag`
//!    (`$42DF`, "the paddle has driven the gun at least once") stays `0` on every band,
//!    including the one with the port hard over, and both gun angles stay where the
//!    restart put them (`$04`/`$04`). The reason is visible in the same data: the
//!    calibration and the frame body's own reading are the *same* byte, so the movement
//!    detection has nothing to move on. Arming `$42DF` needs the port to **change between
//!    frames** — measured as a fact (a port taken from 0.60 to 0.0 between two frames sets
//!    `$42DF`, puts the reading into `$42E1`, and starts the gun slewing `$04 → $08 → $0C`)
//!    but not yet compared field-for-field with the domain, which is where this corpus
//!    goes next.
//!
//! ## 【P139a】frames that *move* the gun: the first multi-frame corpus off the rest
//!
//! [`the_gun_chases_a_paddle_that_moves_between_frames`] is that comparison. Four corpora
//! of five frames each, the port moved (or held) between frames, the board ridden with
//! the fused layer off so every `read_paddle` call is counted, and the domain driven
//! beside it — [`Game::opening_after_keyloop`] for the first frame and
//! [`sabotage_domain::Game::tick`] after it, each frame handed the count the board's own
//! call of that frame produced. Twenty boundaries, and on every one of them
//! [`crate::domain_tick_frame_tests::diff_fields`] is empty and the whole 8 KiB page is
//! byte-identical. What the board adds to the picture:
//!
//! * **while the reading does not change, `$42DE` alternates every frame** (port 1, 0, 1,
//!   0 …): the small-move arm ends in the `EOR #$01` flip, so the game reads the two ports
//!   on alternate frames. **Once a move is big enough to arm `$42DF`, the alternation
//!   stops** and the index sticks at 1 — both arms of the movement detection now have
//!   board witnesses, where before P139a the big-move arm had never been ridden.
//! * **`$42DF` arms on the first frame whose reading differs from the stored byte**
//!   (frame 2 of every moved corpus, and never in the held corpus), after which
//!   `desired_gun_angle` is the reading and `current_gun_angle` slews toward it at four
//!   steps a frame — and it **reverses** when the target moves past it (`walk up`:
//!   `$04 → $08 → $0A → $06` as the target went `$1D → $0A → $04`).
//! * unlike P135a's and P137a's latches, **this corpus does reach the picture**: the held
//!   and the dropped bands leave different pages, pinned to an exact byte count.
//!
//! ## 【P140a】the gate's dead band is one pixel wide, and the inert arm writes nothing
//!
//! [`the_dead_band_is_exactly_one_pixel_wide`] walks the movement gate from both edges:
//! `$17 → $16` and `$17 → $18` (one pixel either way) stay **inert** — no `$42DF`, no
//! `desired_gun_angle`, and `paddle_num` keeps alternating — while `$17 → $15` and
//! `$17 → $19` (two pixels either way) arm it. The creep band is what makes those edges
//! mean something: it steps `-1` on one port-1 frame and `-2` on the next, and the latch
//! **does** fire, which is only possible if the inert arm left `paddle_prev[1]` holding
//! `$17` rather than latching the `$16` it had just read. Two more shape facts fall out of
//! the page axis: the two one-pixel bands end on byte-identical pages (the dead band
//! cannot be seen there at all), and the two armed bands also end on byte-identical pages
//! although their targets are twelve apart — both guns *ended* at `$14`, because the
//! picture is drawn from `$42E2` and never looks at `$42E1`.
//!
//! ## 【P141a】the four-unit turn is an upper bound: the arriving frame moves the remainder
//!
//! [`the_gun_lands_on_the_target_instead_of_stepping_past_it`] runs two fifteen-frame bands
//! to the end of a slew instead of letting go mid-way. `$04 → $2A` arrives as eight frames
//! of `+4` and a ninth of `+2`; when the target is flipped mid-slew the gun stops on the
//! new byte with a `+3`. Both landings are inside the pinned `current` columns, so the
//! domain's `clamp(-4, 4)` turn law is now witnessed by the board rather than only by its
//! own unit tests — and the settled frames after each landing keep `$42DE` at 1, which is
//! the [`crate::domain_turret_input_tests`] law ("the sel flag gates the flip") riding a
//! real corpus for the first time.
//!
//! ## 【P152a】the hand stops being a script: aiming at what is falling doubles the ride
//!
//! 【P151a】explained the deaths, so the target became obvious: a walker is a **landed para**,
//! and the only window in which a shell can reach one is before it lands.
//! [`a_player_that_aims_at_what_is_falling_doubles_the_guns_life`] hands the paddle to a rule
//! over entity records — aim at the lowest descending para, else the lowest aircraft — picking
//! the angle by maximising a dot product against [`flight_vector`], which is legal because
//! `SHELL_DELTA_TABLE` is a **unit fan** (asserted) and because [`port_for_angle`] round-trips
//! all 49 aimable angles through `read_paddle_value` (asserted). The trigger rules are the two
//! 【P150a】 ones unchanged, so only the hand differs: the empty-barrel ride dies at **1,282**
//! instead of 704 and the held ride at **2,033** instead of 1,340, shooting down **12** paras
//! and 12 aircraft (first para at f151). Both die on the *same* scene, `(1,$04,$04,1,[$34,$04])`,
//! where P150a's two unaimed scenes differ from each other — the scene is a fingerprint of the
//! hand, not of the trigger — and both supply the positive witness P151a lacked: `$5B28` 2 with
//! the walker on side-2's boundary column **21**. Still 0 difficulty, still one seed, and the
//! hand lags (49.8% of aimed boundaries land on the asked angle; the barrel moves 4/frame).

//! ## 【P153a】the hand learns to lead: 2,033 frames becomes 5,219, and the wave arming lands
//!
//! P152a left the hand **lagging** — 49.8% of aimed boundaries reach the asked angle, worst 40
//! units — and asked what that lag costs. [`leading_the_falling_row_reaches_the_wave_flip_the_player_caused`]
//! changes the crosshair only: aim where the target **will** be, using the record's own
//! previous-row mirror for its speed and [`LEAD_PIXELS_PER_FLIGHT_FRAME`](sabotage_domain::LEAD_PIXELS_PER_FLIGHT_FRAME)
//! for the shell's flight
//! time (the harness's estimate, not the machine's integrator). The target chooser is
//! P152a's, word for word, so one variable moves: the held ride lives 2,033 → **5,219** frames
//! and becomes the first ride in this file to outlive the wave arming it shares with the quiet
//! bands — **f4,637** `$42DA = $64`, `$42EF` 1, budget `(0+1)*4` = 4, first live bomb f4,922,
//! zero `park_*` calls. ★That frame is not something a hand buys: V2 and V3 die 147 frames
//! apart and arm on the **same** frame, which is also 【P129a】's quiet-band frame and where
//! 【P132a】's `3×256×6` arithmetic puts it. ★What the ride newly *dies of* is new: the bomb's
//! own detonation tail loads `$42E8` twice (f5,072/f5,120 — the first countdown never finished,
//! so death is the **last** detonation + 99), where P151a had only the walking saboteur.
//!
//! ## 【P154a】shooting the bombs spends the wave's whole budget, and the head lifts the difficulty
//!
//! [`a_player_that_shoots_the_bombs_spends_the_whole_drop_budget_and_lifts_the_difficulty`] is
//! P153a's ride with the **target order** changed: [`shoot_the_bombs_first`] points at the
//! lowest live bomb first and only then falls back to the para law, sharing [`led_angle`] with
//! it so the two rides differ in one variable. ★The frames are the small part (5,219 → 5,282).
//! ★What the ledger had never seen without handing it over: the drop budget reads **0** at
//! f5,132, and the very next boundary `$42E0` reads **1** — with `$42DA` back at 0 and both
//! drop thresholds reloaded from the tables at the new difficulty, the shape 【P132a】 measured
//! on a budget it had parked itself. 【P129a】's gate had never been *allowed*; 【P131a】 read
//! 33,869 boundaries with this byte never at 0. The mechanism runs backwards from intuition:
//! the budget is spent when a bomb is **dropped**, not when it lands, so what the bomb-shooting
//! law buys is life, and a longer life is exactly what spends all four drops of a wave.
//! ★A bomb cannot be dodged: the detonation gate reads the record's **row** and the `$81`
//! page-contact flag, never a column or a distance — the ride still dies on the last
//! detonation + 99 (5,183 + 99 = 5,282). ★What it can do is retire one above the floor: a
//! record went inactive at row **137**, where that gate does not even read the slot, paying
//! points on the frame and appearing in neither kill list — elimination, not page-contact
//! evidence.
//!
//! ## 【P151a】the frame every whole-life witness dies on stops being a magic number
//!
//! 720 (【P142a】/【P147a】/【P149a】), 1,737 (【P148a】), 1,200 (【P149a】), 704 and 1,340
//! (【P150a】) were all pinned and none was ever *explained*. [`the_death_the_rides_keep_landing_on_is_one_saboteur_arrival_plus_ninety_nine_frames`]
//! explains them on the three rides P150a already runs: each dies **exactly 99 frames after the
//! frame the gun-destroy timer was armed** (explode edges at 621 / 1,241 / 605), and the arming
//! is not a collision — no flier, no para, no bomb is alive on that boundary. The walker's ground
//! scan reaching the gun's boundary column writes `$FF` into `$41E8`; the gun-timer tail runs in
//! the same frame, zeroes the angle, XORs the pedestal, calls `add_shrapnel` with **its own**
//! burst (kind 4, `col_hi $12`/`col_lo $2` = the fourteen fragments in columns 18-19, with
//! **nothing live the frame before** — which is also what rules out the bomb hit leg, the only
//! other writer of `$FF`, since that one retires a live bomb), reloads `$64` and DEC's it, so the
//! byte a boundary can see is `$63` and 99 more DEC's end the frame in `warm_init`. The held
//! ride's walker is caught standing on the side-1 boundary column `16`. Not proven: a live bomb
//! as the writer (this corpus never gets one), the side-2 boundary column (the exit returns
//! before the walk re-seeds, so `$5B29` reads `$00` on those two rides), and above all **how a
//! player would prevent it** — which is what the next batch owes: the rides die to the walking
//! saboteur, not to the fliers.
//!
//! ## 【P150a】the trigger comes from a rule over the model, not from the frame counter
//!
//! 【P149a】's presses were `frame % 4 == 0`, so the *timing* of the wave was still the test's
//! even though everything downstream was the board's. [`a_rule_over_the_guns_own_state_pulls_the_trigger`]
//! hands the trigger to a rule over the domain's own boundary state instead — whether the gun
//! answers to the paddle (`paddle_sel_flag`) and how many of the player's own shells are still
//! in the air — with no frame number in the decision at all. Waiting for an **empty barrel**
//! yields one shot every 21 frames, which nobody chose: it is the flight time of the shell the
//! rule waits for, one record live at a time, 29 shots across the life, three flier tails paid
//! — and the ride dies at frame **704**, *sixteen frames before* the button-at-rest control
//! (720), on the same five death bytes. **Holding the trigger** presses on all 1,336 remaining
//! frames and still only gets **284** shots out, at gaps of 4, 5 or 8 and never faster:
//! `$42D8`'s twelve ticks over the frame's three polls floor it at one per four frames, so
//! P149a's authored cadence was not a choice but the machine's ceiling. That player dies at
//! **1,340** on a different scene (the gun at its `$34` clamp). 2,046 boundaries, `diff_fields`
//! empty and the page byte-identical on every one — the ledger's widest corpus, with the wave's
//! timing now the player's and everything after it the board's. The rule is harness-side (no
//! `PlayerPolicy` in the domain yet), it reads two bytes rather than the page, and both scores
//! still end at zero against `$42E0` = 0.
//!
//! ## 【P149a】the fire button joins the differential, and the shells change when the gun dies
//!
//! Every whole-frame witness in this file — and every one in the ledger — has kept
//! `$C061`/`$C062` at rest, so the standing caveat "键盘与 `$C061`/`$C062` 照旧静止" never
//! moved, and the P126a–P133a debt ("the wave has to be *produced* by the player, not handed
//! over by the test") stayed where it was. [`domain_button_tests`] has the debounce law, but
//! only at routine level: no board band had ever ridden it.
//! [`firing_the_button_buys_the_gun_four_hundred_and_eighty_more_frames`] presses the button
//! once every four frames from frame 20 — same steering plan, same derived counts, fused layer
//! on, no `$4225` stop, nothing taken off the CPU — and rides the board for **1,201
//! boundaries** with `diff_fields` empty on every one and the page byte-identical on every one.
//! The button axis is inside the differential now.
//!
//! Three laws come out of the board rather than off a probe register:
//!
//! * the cadence is the machine's. `check_button_step` runs up to three times a frame (`$4135`,
//!   `$427D`, `$415C`) and a live `$42D8` burns one tick per call, so under a one-frame press
//!   every four frames the boundary value walks `10, 11, 12` — and the **fourth** press, which
//!   finds three ticks still burning, spends all three calls decrementing and is never seen at
//!   all. A press is worth a shot only when the debounce has emptied inside that frame.
//! * the wake order is the find loop's. Each landed press takes the first free record of the
//!   eight: the slot vector walks `[1,0,…] → [1,1,0,…] → [1,1,1,0,…] → [1,1,1,1,0,…]`, and on
//!   the swallowed frame the census does not move even though four records were free.
//! * the shells do the game's work. At frame 91 the player's own shell brings down a flier:
//!   the census 3 → 2, twelve fragments, sound effect 8, and the BCD score `0 → 5` —
//!   [`sabotage_domain::ShellTailKind::Flier`]'s own delta. The next press pays the shot's own
//!   point (`$5E7B JSR $5BE6 reduce_score`): `5 → 4`. Shell records, score, fragments, sound
//!   pair and page all agree on both sides.
//!
//! And the axis has a **consequence**. The same seed and the same steering plan with the
//! buttons at rest dies at frame 720 — the control ride re-measures P142a's pinned frame inside
//! this test — while with the presses live it dies at frame **1,200**, on a byte-identical
//! death scene (`$42DF/$42E1/$42EA/$42DE/$42DB` all the same). Shooting does not change how the
//! gun dies in this corpus; it changes how long it takes.
//!
//! ## 【P148a】a second death, and the third life reads like the second
//!
//! One life closed at P147a; the item left in the ledger was the second one. Every witness in
//! this file died exactly once, so "the restart wipes the gun and re-calibrates from the tail"
//! had never been seen happening twice — and nothing in the corpus said whether the board,
//! after a second death, parks in the key loop again or shows a game-over screen.
//! [`a_second_death_and_the_third_life_also_run_on_derived_counts`] keeps
//! [`steer_zigzag_port`] running across the first restart, so the second life is steered by
//! the plan already in use: it dies **again** at frame 1737 (1,017 frames later), armed and
//! 21 units from its target. 1,754 boundaries — life 1 + parks + restart + life 2 + parks +
//! restart + ten frames of life 3 — fused layer on throughout, no `$4225` stop, no count taken
//! off the CPU, `diff_fields` empty everywhere except the two death frames' standing口径, and
//! the page byte-identical on all of them.
//!
//! The second restart is **indistinguishable from the first**: same derived tail pair
//! `[(0,0),(1,75)]`, same `X`/`A` latch, same five board bytes afterwards, and the ten frames
//! that follow come out byte-identical to the column P142a measured off `$4225` for the life
//! after the *first* death. Both deaths also park in `KEYLOOP`, so two lives are spent without
//! the game ending, and `$42E0` plus the score are still `0` at boundary 1,754 — this corpus is
//! still the difficulty-0 shape the rest of the ledger is labelled with.
//!
//! ## 【P147a】a whole life, steered by the reading model alone
//!
//! [`the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun`] is the widest paddle
//! witness in the crate — 734 boundaries, a death mid-slew, a restart, a second life — and
//! also the most instrumented: it defuses the fused read layer so `$4225` can be stopped on,
//! feeds the domain the count it stopped and read, reads `X`/`A` for the tail and the latch,
//! and hardcodes `[0, 150]` for the opening. It proved the movement gate against the board;
//! it could not say whether the board was also the source of the domain's input.
//! [`a_whole_life_rides_on_derived_counts_alone`] rides the same port plan with the fused
//! layer **on**, no `$4225` stop, and no count taken off the CPU: each frame's pair comes
//! from the harness's own port position through [`read_paddle_count_in_window`], and the port
//! comes from the **domain's** `paddle_num` — if the two models ever disagree about `$42DE`,
//! the frame is fed the wrong port's count and goes loud on that same frame. The pairs P142a
//! measured are reproduced byte for byte: the tail's `[(0,0),(1,75)]`, the restart body's
//! `(1,75)`, the death frame's `(1,150)`, all ten of the new life's, and the opening's
//! `[0, 150]`, which is derived here instead of hardcoded. `diff_fields` empty and the page
//! byte-identical on all 734 boundaries; the one CPU read left, `$40DD`'s `X`/`A`, is an
//! oracle the derivation predicts one line before looking.
//!
//! This is the shape the rest of the project is aimed at: for one whole life the machine is
//! asked only for state and picture, and the paddle axis from knob to gun — position, bus
//! window, count, normalized angle, movement gate — is closed inside the domain.
//!
//! ## 【P146a】the page cannot tell the top clamp byte from one unit below it
//!
//! P145a's bottom-clamp finding (a gun on `$05` draws exactly like one on `$04`) had no
//! top-side counterpart, because both of its dead bands never moved the gun at all.
//! [`the_page_cannot_tell_the_top_clamp_byte_from_one_unit_below`] walks the gun from `$04` up
//! to `$34`, `$33` and `$32` in three bands that differ only in the byte they park on (anchor:
//! count 48, which normalizes to `$30` and arms all three) and compares the finished pages:
//! `$34` vs `$33` differs at **0** byte positions, `$34` vs `$32` at 8, and a gun that never
//! left `$04` differs from a gun at the top at 17. The page's angular step at the top clamp is
//! one unit, exactly as at the bottom — which is why a one-unit claim has to be carried by
//! `diff_fields` and never by the picture.
//!
//! The walk is a reading of its own: every frame is `+4` until `$30`, and the very next frame
//! is `+4`, `+3` and `+2` in the three bands. P141a/P143a saw remainders only mid-slew; here an
//! exact landing and two shortened ones sit on the same frame index in bands whose other
//! columns are byte-identical.
//!
//! ## 【P145a】the dead band is one pixel wide at the clamps too, and a clamp byte is only ever reached from inside it
//!
//! P140a measured the ±1 from a single anchor (`$17`) and named the clamps as the gap.
//! [`the_dead_band_is_still_one_pixel_wide_at_both_clamps`] reaches both clamp bytes without
//! poking memory — whatever port 1 sits on while the restart tail runs becomes
//! `paddle_prev[1]`, so parking it anchors `$34` and `clamp_band_port(224)` anchors `$04` —
//! and from each anchor feeds the neighbouring byte and the one beyond it. Six bands × ten
//! frames = 60 boundaries, `diff_fields` empty and the page byte-identical throughout:
//! `±1` never arms and never stores (`$34→$33`, `$04→$05`), `±2` arms on the first frame the
//! loop reads port 1 (`$34→$32`, `$04→$06`), so the width is bracketed at **both ends of the
//! travel** and not only at `$17`. It is also the first dead-band batch that never defuses
//! `read_paddle`: P144a's [`read_paddle_count_in_window`] supplies every count, so all sixty
//! boundaries ride with the fused layer on.
//!
//! Two readings came along. Arming and landing can be the same frame — anchor `$04`, feed
//! `$06`, and the gun moves `+2` already onto its target — and one band arms on `$05` then
//! finds **both** neighbours dead, `$04` below and `$06` above: a clamp byte is never a
//! target, only a place to be standing. That band is also the page axis's best witness here:
//! its gun really sits on `$05`, one unit off the parked `$04`, and the page is byte-identical
//! (`CLAMP_DEAD_VS_PARKED_PAGE_BYTES`), while the same gun on `$06` shows at
//! `CLAMP_ARMED_BOTTOM_PAGE_BYTES` = 7 positions. The drawing's own step at the bottom clamp
//! happens to be as wide as the input dead band — worth remembering before anyone reads
//! "invisible" as "did not happen".
//!
//! ## 【P144a】the count stops coming from the board: `position → window → count → angle`
//!
//! Every band above *measures* its per-frame count by defusing `read_paddle` and stopping the
//! 6502 at `$4225`. [`the_paddle_count_the_frame_loop_needs_no_longer_comes_from_the_board`]
//! is the first ride here that does not: the fused layer stays ON, there is no stop and no
//! `m.cpu.y` read anywhere. Its `GunInput::paddle_count` is **derived** — the port position
//! times the bus's own `PADDLE_SCALE`, divided by the eleven accesses one pass of the poll
//! loop at `$4220-$4224` costs (`PADDLE_POLL_LOOP_ACCESS`) — through
//! [`read_paddle_count_in_window`]. Twenty boundaries later the five pinned columns are the
//! bytes P141a's band-1 measured, 150 and 75 included, with `diff_fields` empty and the page
//! byte-identical on every frame. So `$4212` is now modelled on both halves — this division
//! for the timing, [`read_paddle_value`] for the normalization — and a front end that knows
//! where the paddle is no longer needs a CPU to find out what the frame will see.
//!
//! What that does *not* buy: `PADDLE_SCALE` is this emulator's one-shot model, not hardware,
//! and the `FF` ceiling saturates where a real 6502's `INY` would wrap; the ride covers one
//! port plan inside one life, with the keyboard and `$C061`/`$C062` still at rest.
//!
//! ## 【P143a】the remainder has a sign: `$34→$31` is `−3`, and both clamp bytes are landed on
//!
//! [`the_gun_lands_on_the_remainder_going_down_and_on_both_clamps`] finishes what P141a left
//! named: two 36-frame bands (72 boundaries, per-field plus whole page) in which one gun arms
//! at the top clamp, lands on it, and then comes down in **three short steps** —
//! `$34→$31` (`−3`), `$2D→$2C` (`−1`), `$30→$2E` (`−2`) — climbs back onto `$34` with `+1` from
//! `$33`, walks all the way to `$06`, and stops on `$04` with `−2`. Two `assert_ne!` per landing
//! say a blind four-unit step would have walked past the byte, and no frame ever puts
//! `$42E2` outside `[$04, $34]`, so both ends of the travel are now witnessed as *stops* rather
//! than as arithmetic limits. The page axis has teeth again: the two bands' last pages differ at
//! 19 byte positions (`CLAMP_VS_CLAMP_PAGE_BYTES`) — fewer than P141a's 20 for a three-times-
//! smaller gun gap, which is why that constant is a shape pin and not a ruler.
//!
//! ## 【P142a】death while the paddle is live: the reload tail re-calibrates, the restart wipes
//!
//! Every band in this module so far lives inside one life. [`the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun`]
//! rides the same seam across a death: port 1 zigzags every four frames for 720 frames, so
//! the gun is arming or slewing when the board finally lands in the key loop, and the whole
//! ride is compared per frame (734 boundaries, whole page included). Four things the board
//! then says about the restart itself:
//!
//! * **the tail's calibration byte comes from wherever the paddle actually is.** `$40DD`'s
//!   `A` on this ride is `$2A` — `read_paddle_value(75)`, the second tail reading of a port
//!   that had moved — where every parked band pinned `$34`. P137a's ordering law holds; its
//!   *value* was an artifact of parked paddles.
//! * **the restart re-calibrates `paddle_prev[1]` from that tail** (`$17` → `$2A`) and wipes
//!   `paddle_sel_flag`, both gun angles and `paddle_num`. So P139a's "arming never
//!   un-latches" is true only *within* a life: the reload tail sends `$42DE` back to 0 and
//!   the next frame body reads port 0 again — the first port-0 body read since frame 3.
//! * **the restart frame is inert for the opening frame's reason**: it reads port 1, and the
//!   byte it reads is the byte the tail just stored (`$2A`, no bus jitter), so
//!   `paddle_sel_flag` stays 0 and the gun stays where the restart put it. `RestartInput` +
//!   `GunInput` is the same seam as the opening, on a non-parked ride.
//! * **`restart_after_death` needed no rule change**: 734 boundaries, `diff_fields` empty on
//!   all of them and the death frame carries only the standing `awaits_key` difference.
//!
//! ## 【P183a】every door in this file is a hand's door: no `RestartInput`, no byte-shaped tick
//!
//! This module grew the paddle rules, and it was also the last corpus that still **named the
//! `$C000` byte to start a life**: 12 openings went through [`Game::opening_after_keyloop`],
//! 5 seeded openings through this file's byte-gate helper, 2 restarts through
//! [`Game::restart_after_death`] carrying a `RestartInput`, and 14 frames through a record whose
//! keyboard half only ever carried `0`. All 33 now come through the doors the rest of the
//! workspace uses — [`Game::opening_from_press_by_hand`], `opening_from_press_seeded`,
//! [`Game::press_key`] + [`Game::restart_from_press_by_hand`] — and every frame after them is
//! `Game::tick(count, buttons)`. What that buys is not tidiness: the keyboard half those frame
//! bodies see is now the session's **own spent latch** (the bare steer code, `$59`) instead of a
//! `0` a harness typed, so 33 more openings are tested on the same door the board-free rides run
//! on — and `GunInput::keyboard` has no reader left anywhere in this file. The corpus did not
//! move: 560 passed / 38 ignored, and every number quoted above it with it, which is what makes
//! this a transcription rather than a re-tune.
//!
//! ★Two mutations say the new doors carry the old doors' weight: `band.third` → `band.third + $40`
//! in [`the_opening_frame_holds_with_a_moved_paddle`]'s domain-authored opening answers with five
//! fields off (`desired_gun_angle` 44 against the board's 4, `paddle_num` 1 against 0, and three
//! more), and deleting the one `press_key` from
//! [`the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun`]'s restart answers
//! `StillWaiting` to a press the board takes. ★What this does **not** close: a ride still builds
//! one `GunInput` *record* per frame to tell board and domain the same count (that record's
//! keyboard half is `quiet_input()`'s `0`), and the field itself stays for `turret_input_step` to
//! read — P183a removed readers, not the field.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::{booted_machine, booted_machine_seeded, RNG_STEP};
use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{
    read_paddle_count_in_window, read_paddle_value, Bcd16, DomainSnapshot, Game, RestartOutcome,
    BOMB_CONTACT_FLOOR, BOMB_SLOTS,
};

/// The steer key the key loop accepts: `$D9` ("Y").
pub(crate) const STEER_KEY: u8 = 0xd9;
/// ★【P178a】The steer key's seven-bit **code** — what a hand offers. [`STEER_KEY`] is what a
/// board's `$C000` **answers** with while that press is unread, and
/// ★【P186a】
/// [`Game::restart_from_press_by_hand`]/[`Game::opening_from_press_by_hand`] are where one becomes
/// the other: a code goes in, and the byte the loop and the body each read comes back out of the
/// session's own latch — the byte-shaped siblings of those two doors are gone.
const STEER_CODE: u8 = STEER_KEY & sabotage_domain::KEY_CODE_BITS;
/// The late-entry header, where the latch is read off the CPU.
pub(crate) const LATE_ENTRY: u16 = 0x40DD;
/// `$4225` — `TYA`, the first instruction after the count loop, so `Y` is still the raw
/// count and `X` is still the port index the call was made with. Only visible with the
/// fused routine layer off, because with it on the whole of `$4212` is one `step`.
const COUNT_EXIT: u16 = 0x4225;
/// `$42DB` — the drop budget the late entry arms with `A`.
const DROP_BUDGET: u16 = 0x42DB;
/// `$42E0` — the difficulty the late entry restacks from `X`.
const DIFFICULTY: u16 = 0x42E0;
/// `X` at `$40DD` on every band, moved paddle or not: the same
/// [`sabotage_domain::RESTART_LATE_ENTRY_X`] P134a pinned for parked ones.
const LATE_X: u8 = 0xff;

/// One paddle band: where the two ports sit, and what the board leaves behind.
struct PaddleBand {
    label: &'static str,
    /// `bus.paddle[0]` — the port `$C064` answers, which `$42DE = 0` selects.
    port0: f64,
    /// `bus.paddle[1]` — `$C065`, selected by `$42DE = 1`.
    port1: f64,
    /// The `Y` the count loop leaves, per calibration call, **in the order the calls
    /// happen**. Pinned, not recomputed: the emulator's timing model is a dependency of
    /// these numbers, so a change to `PADDLE_SCALE` has to show up here as a failure.
    counts: [u8; 2],
    /// The `A` the tail hands `$40DD`.
    late_a: u8,
}

/// The bands. Every one of the six count/`A` pairs is a board reading, taken with both
/// the fused layer on and off (they agree, which is asserted per band).
const BANDS: [PaddleBand; 8] = [
    // Both paddles parked: what every ride in the repo has always ridden, and the only
    // row here whose two readings are indistinguishable.
    PaddleBand {
        label: "parked",
        port0: 0.0,
        port1: 0.0,
        counts: [0, 0],
        late_a: 0x34,
    },
    // The dead band: 25 counts still normalizes to the resting $34, so the opening every
    // ride has been riding is not balanced on a knife edge — the reading survives the
    // first ~14% of the port's travel ($24 counts / 250 counts per unit).
    PaddleBand {
        label: "port 1 just off rest",
        port0: 0.0,
        port1: 0.10,
        counts: [0, 25],
        late_a: 0x34,
    },
    // ★ The discriminating band. Port 0 is hard over and its count is far past the dead
    // band — read_paddle_value(150) = $17 — yet the latch still reads $34.
    PaddleBand {
        label: "port 0 hard over",
        port0: 0.60,
        port1: 0.0,
        counts: [150, 0],
        late_a: 0x34,
    },
    PaddleBand {
        label: "port 1 at a third",
        port0: 0.0,
        port1: 0.30,
        counts: [0, 75],
        late_a: 0x2a,
    },
    PaddleBand {
        label: "port 1 at two thirds",
        port0: 0.0,
        port1: 0.60,
        counts: [0, 150],
        late_a: 0x17,
    },
    PaddleBand {
        label: "port 1 near the end",
        port0: 0.0,
        port1: 0.90,
        counts: [0, 225],
        late_a: 0x04,
    },
    // Past the end of the model: the count loop runs out of `Y` first, so the count
    // clamps at $FF and the normalizer's other clamp ($30) is what bounds `A` at $04 —
    // the same byte the 0.90 band reaches, i.e. the top of the travel saturates.
    PaddleBand {
        label: "port 1 past the end",
        port0: 0.0,
        port1: 1.60,
        counts: [0, 255],
        late_a: 0x04,
    },
    // Both ports moved together, so the two counts differ from every single-port row and
    // the row cannot be satisfied by reading the wrong one of them.
    PaddleBand {
        label: "both ports",
        port0: 0.45,
        port1: 0.45,
        counts: [112, 112],
        late_a: 0x20,
    },
];

/// Park the CPU at the key loop, hold the steer key, and stop mid-restart-frame at
/// `$40DD` with the latch in the registers.
fn ride_to_the_latch(m: &mut SemanticMachine) -> (u8, u8) {
    m.key_down(STEER_KEY);
    let reached = m.run_until(|pc| pc == LATE_ENTRY, 100_000);
    assert!(
        reached.is_ok(),
        "the steer key never reached the late-entry header"
    );
    (m.cpu.x, m.cpu.a)
}

/// Stop at every `$4225` until the late entry, and hand back the `(port index, count)`
/// pair of each calibration call in the order the tail makes them. Needs the fused layer
/// off; the latch is re-read here too, and the test asserts it is the same byte.
fn count_calls_in_order(m: &mut SemanticMachine) -> (Vec<(u8, u8)>, (u8, u8)) {
    m.key_down(STEER_KEY);
    let mut visits = Vec::new();
    let mut late = (0u8, 0u8);
    for _ in 0..8 {
        if m.run_until(|pc| pc == COUNT_EXIT || pc == LATE_ENTRY, 100_000)
            .is_err()
        {
            break;
        }
        if m.cpu.pc != COUNT_EXIT {
            late = (m.cpu.x, m.cpu.a);
            break;
        }
        visits.push((m.cpu.x, m.cpu.y));
        m.step();
    }
    (visits, late)
}

/// **The reload tail's latch follows port 1, and the board's normalizer is the domain's
/// normalizer.** Pinned per band; see the module header for the four claims and the four
/// things they stop short of.
#[test]
fn the_paddle_behind_the_restart_latch() {
    let mut parked_page: Option<Vec<u8>> = None;
    for band in BANDS {
        // ---- the fused layer on: the byte the game actually carries ---------------
        let mut m = booted_machine(0);
        m.set_paddle(0, band.port0);
        m.set_paddle(1, band.port1);
        let late = ride_to_the_latch(&mut m);
        assert_eq!(
            late.0, LATE_X,
            "{}: the X half of the latch moved with the paddle",
            band.label
        );
        assert_eq!(
            late,
            (LATE_X, band.late_a),
            "{}: the $40DD latch the board left moved",
            band.label
        );
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "{}: the latch's frame did not land in MAIN",
            band.label
        );
        assert_eq!(
            (m.peek(DROP_BUDGET), m.peek(DIFFICULTY)),
            (band.late_a, 0),
            "{}: the late entry did not arm $42DB with its own A, or restacked $42E0 as \
             well",
            band.label
        );

        // ---- the same opening, authored by the domain with the board's own counts --
        let game = Game::opening_from_press_by_hand(
            Bcd16::ZERO,
            STEER_CODE,
            band.counts,
            0,
            [false, false],
        );
        let board: DomainSnapshot = m.domain_snapshot();
        assert_eq!(
            game.snapshot().bomb_drop_counter,
            board.bomb_drop_counter,
            "{}: handed the board's own two counts, the domain armed its drop budget with \
             a different byte",
            band.label
        );
        assert_eq!(
            (
                game.snapshot().bomb_drop_counter,
                game.snapshot().difficulty
            ),
            (band.late_a, 0),
            "{}: the domain's byte is not the byte the board's latch became",
            band.label
        );

        // ---- the fused layer off: the two calls, in order, with raw counts ---------
        let mut d = booted_machine(0);
        d.defuse_routines(true);
        d.set_paddle(0, band.port0);
        d.set_paddle(1, band.port1);
        let (visits, defused_late) = count_calls_in_order(&mut d);
        assert_eq!(
            visits,
            vec![(0, band.counts[0]), (1, band.counts[1])],
            "{}: the calibration calls are not the pinned (port, count) pair in the \
             pinned order",
            band.label
        );
        assert_eq!(
            defused_late, late,
            "{}: the fused routine layer changed a timing reading",
            band.label
        );

        // ---- the normalizer, at a count that is not zero --------------------------
        assert_eq!(
            read_paddle_value(band.counts[1]),
            band.late_a,
            "{}: read_paddle_value({:#04x}) is not the byte the board's own shift/subtract/\
             clamp chain left in A",
            band.label,
            band.counts[1]
        );
        // ---- the picture: nothing at all moves ------------------------------------
        let page = page_of(&m);
        assert_eq!(
            page.len(),
            8_192,
            "{}: not the whole HIRES page",
            band.label
        );
        match &parked_page {
            None => parked_page = Some(page),
            Some(base) => assert_eq!(
                page.as_slice(),
                base.as_slice(),
                "{}: a moved paddle changed the opening frame's page, so the claim that \
                 the latch byte spends itself only later is wrong",
                band.label
            ),
        }
    }

    // The discriminating band has to stay discriminating: if the first reading ever
    // normalizes to the same byte as the latch, the ordering claim above is vacuous.
    let first = BANDS
        .iter()
        .find(|b| b.port0 > 0.0)
        .expect("the band table lost its first-port band");
    assert_ne!(
        read_paddle_value(first.counts[0]),
        first.late_a,
        "port 0's count no longer normalizes away from the latch, so no band here can \
         tell the first reading from the second"
    );
}

/// 【P138a】One opening frame, authored with a moved port and compared with the board on
/// every axis the ledger has. Pins per band: see the module header's P138a section.
#[test]
fn the_opening_frame_holds_with_a_moved_paddle() {
    /// `$42E1`/`$42E2` after the opening frame with the paddle at rest or hard over: the
    /// restart's gun angles, unmoved. See the module header, P138a item 3.
    const GUN_AT_RESTART: (u8, u8) = (4, 4);
    /// `$42DE` after the opening frame: the tail leaves 1, the frame body's one call flips
    /// it to 0 (its reading matches the byte the calibration just stored, so the move is
    /// small, and a small move is an `EOR #$01`).
    const PADDLE_NUM_AFTER_FRAME: u8 = 0;
    /// `$42DF` after the opening frame on every band, port moved or not.
    const SEL_STILL_LOW: u8 = 0;

    struct OpeningBand {
        label: &'static str,
        port0: f64,
        port1: f64,
        /// The tail's two calibration counts, pinned by [`the_paddle_behind_the_restart_latch`].
        counts: [u8; 2],
        /// The first frame body's own count at `$4225`, read with the fused layer off.
        third: u8,
        /// `$42DC`/`$42DD` at the frame boundary: the calibration pair, then the frame
        /// body's own write over index 1.
        paddle_prev: [u8; 2],
        /// `$42DB` at the frame boundary — the latch byte from P137a.
        budget: u8,
    }

    let bands = [
        OpeningBand {
            label: "parked",
            port0: 0.0,
            port1: 0.0,
            counts: [0, 0],
            third: 0,
            paddle_prev: [0x34, 0x34],
            budget: 0x34,
        },
        OpeningBand {
            label: "port 1 at a third",
            port0: 0.0,
            port1: 0.30,
            counts: [0, 75],
            third: 75,
            paddle_prev: [0x34, 0x2a],
            budget: 0x2a,
        },
        OpeningBand {
            label: "port 1 at two thirds",
            port0: 0.0,
            port1: 0.60,
            counts: [0, 150],
            third: 150,
            paddle_prev: [0x34, 0x17],
            budget: 0x17,
        },
        OpeningBand {
            label: "port 1 near the end",
            port0: 0.0,
            port1: 0.90,
            counts: [0, 225],
            third: 225,
            paddle_prev: [0x34, 0x04],
            budget: 0x04,
        },
        // The port that moves the latch is the one this frame reads, so the band where the
        // *other* port is hard over is the one that shows the frame body is not reading it:
        // its count stays 0 and `$42DC` keeps the calibration's $17 with nothing over it.
        OpeningBand {
            label: "port 0 hard over",
            port0: 0.60,
            port1: 0.0,
            counts: [150, 0],
            third: 0,
            paddle_prev: [0x17, 0x34],
            budget: 0x34,
        },
    ];

    for band in &bands {
        // ---- the board, with the fused layer on: the whole opening frame -----------
        let mut m = booted_machine(0);
        m.set_paddle(0, band.port0);
        m.set_paddle(1, band.port1);
        m.key_down(STEER_KEY);
        assert!(
            m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
            "{}: the steer key never reached the late-entry header",
            band.label
        );
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "{}: the opening frame did not land in MAIN",
            band.label
        );
        let board = m.domain_snapshot();
        assert_eq!(
            (board.paddle_prev, board.paddle_num, board.paddle_sel_flag),
            (band.paddle_prev, PADDLE_NUM_AFTER_FRAME, SEL_STILL_LOW),
            "{}: the board's own paddle state after the opening frame moved",
            band.label
        );
        assert_eq!(
            (board.desired_gun_angle, board.current_gun_angle),
            GUN_AT_RESTART,
            "{}: a moved port steered the gun on the opening frame",
            band.label
        );

        // ---- the same frame, authored by the domain with the board's own counts ----
        let game = Game::opening_from_press_by_hand(
            Bcd16::ZERO,
            STEER_CODE,
            band.counts,
            band.third,
            [false, false],
        );
        let diffs = diff_fields(game.snapshot(), &board);
        assert!(
            diffs.is_empty(),
            "{}: the domain authored the opening frame differently from the board: {diffs:?}",
            band.label
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "{}: the domain's opening page is not the board's",
            band.label
        );

        // ---- does the number this frame was handed actually enter the model? --------
        let perturbed = Game::opening_from_press_by_hand(
            Bcd16::ZERO,
            STEER_CODE,
            band.counts,
            band.third.wrapping_add(0x40),
            [false, false],
        );
        assert_ne!(
            perturbed.snapshot().paddle_prev[1],
            board.paddle_prev[1],
            "{}: a frame handed a different paddle count authored the same paddle state, \
             so the agreement above was not this byte's witness",
            band.label
        );

        // ---- with the fused layer off: three calls, and the third one's number -----
        let mut d = booted_machine(0);
        d.defuse_routines(true);
        d.set_paddle(0, band.port0);
        d.set_paddle(1, band.port1);
        d.key_down(STEER_KEY);
        let mut calls = Vec::new();
        for _ in 0..8 {
            if d.run_until(|pc| pc == COUNT_EXIT || pc == MAIN, 100_000)
                .is_err()
            {
                break;
            }
            if d.cpu.pc != COUNT_EXIT {
                break;
            }
            calls.push((d.cpu.x, d.cpu.y));
            d.step();
        }
        assert_eq!(
            calls,
            vec![(0, band.counts[0]), (1, band.counts[1]), (1, band.third)],
            "{}: the opening frame is not the pinned three read_paddle calls",
            band.label
        );
    }

    // Non-vacuity: the bands have to disagree with rest where the test claims they do, or
    // "the page is the same everywhere" would be the boring reading of it.
    let parked = &bands[0];
    for band in bands.iter().skip(1) {
        assert_ne!(
            band.paddle_prev, parked.paddle_prev,
            "{}: this band's paddle state is identical to rest, so it proves nothing",
            band.label
        );
    }
    assert_ne!(
        bands[1].budget, bands[4].budget,
        "the two ports stopped being distinguishable by the drop budget"
    );
}

/// 【P139a】Five frames per band, the port moved between frames, and the domain driven
/// beside the board on every one of them. See the module header's P139a section.
#[test]
fn the_gun_chases_a_paddle_that_moves_between_frames() {
    /// One band: where port 1 sits per frame, what the tail's calibration read, and what
    /// the board leaves per frame. Every per-frame triple is a board reading.
    struct MovingBand {
        label: &'static str,
        /// `bus.paddle[1]` per frame, frame 0 first (port 0 stays parked throughout).
        ports: [f64; 5],
        /// The tail's calibration pair, pinned by [`the_paddle_behind_the_restart_latch`].
        calib: [u8; 2],
        /// `(port index, count)` of that frame's own `read_paddle` call, at `$4225`.
        calls: [(u8, u8); 5],
        /// `$42DF` per frame: the paddle-has-driven-the-gun latch.
        sel: [u8; 5],
        /// `$42E1` per frame: the angle the paddle wants.
        desired: [u8; 5],
        /// `$42E2` per frame: the angle the gun is at, slewing toward `desired`.
        current: [u8; 5],
    }

    let bands = [
        // Held: the reading never changes, so nothing arms and the index alternates.
        MovingBand {
            label: "held",
            ports: [0.60, 0.60, 0.60, 0.60, 0.60],
            calib: [0, 150],
            calls: [(1, 150), (0, 0), (1, 150), (0, 0), (1, 150)],
            sel: [0, 0, 0, 0, 0],
            desired: [4, 4, 4, 4, 4],
            current: [4, 4, 4, 4, 4],
        },
        // Dropped once, hard: frame 2 is the first whose reading differs from the stored
        // byte, and the alternation stops with it.
        MovingBand {
            label: "dropped once",
            ports: [0.60, 0.60, 0.0, 0.0, 0.0],
            calib: [0, 150],
            calls: [(1, 150), (0, 0), (1, 0), (1, 0), (1, 0)],
            sel: [0, 0, 1, 1, 1],
            desired: [4, 4, 0x34, 0x34, 0x34],
            current: [4, 4, 8, 12, 16],
        },
        MovingBand {
            label: "walked down",
            ports: [0.90, 0.70, 0.40, 0.10, 0.0],
            calib: [0, 225],
            calls: [(1, 225), (0, 0), (1, 100), (1, 25), (1, 0)],
            sel: [0, 0, 1, 1, 1],
            desired: [4, 4, 0x23, 0x34, 0x34],
            current: [4, 4, 8, 12, 16],
        },
        // The target runs past the slewing gun, so the gun has to reverse.
        MovingBand {
            label: "walked up",
            ports: [0.0, 0.25, 0.50, 0.80, 1.0],
            calib: [0, 0],
            calls: [(1, 0), (0, 0), (1, 125), (1, 200), (1, 250)],
            sel: [0, 0, 1, 1, 1],
            desired: [4, 4, 0x1d, 0x0a, 0x04],
            current: [4, 4, 8, 10, 6],
        },
    ];

    /// Where the page of the held band and the dropped band part at the last frame: the
    /// barrel is drawn from `$42E2`, so a corpus that slewed the gun draws a different
    /// picture. Pinned because this is the counter-example to P135a/P137a's "the page
    /// cannot see it" — on this corpus the page is the axis that sees it first.
    const HELD_VS_DROPPED_PAGE_BYTES: usize = 15;

    let mut last_pages: Vec<(String, Vec<u8>)> = Vec::new();
    for band in &bands {
        let mut m = booted_machine(0);
        // The fused layer is off so each read_paddle call is visible as a $4225 stop; the
        // layer changes no semantics (P137a checked the latch through both), and every
        // field and page below is compared with the domain, not with the other layer.
        m.defuse_routines(true);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, band.ports[0]);
        m.key_down(STEER_KEY);

        let mut game = Option::<Game>::None;
        for frame in 0..band.ports.len() {
            m.set_paddle(0, 0.0);
            m.set_paddle(1, band.ports[frame]);
            if frame == 0 {
                assert!(
                    m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
                    "{}: the steer key never reached the late-entry header",
                    band.label
                );
            } else {
                // run_until tests its predicate before stepping: leave the MAIN boundary
                // the previous frame stopped on, or the loop below stops without stepping.
                m.step();
            }
            let mut calls = Vec::new();
            while m
                .run_until(|pc| pc == COUNT_EXIT || pc == MAIN, 100_000)
                .is_ok()
            {
                if m.cpu.pc != COUNT_EXIT {
                    break;
                }
                calls.push((m.cpu.x, m.cpu.y));
                m.step();
            }
            assert_eq!(
                calls,
                vec![band.calls[frame]],
                "{}: frame {frame} is not the pinned single read_paddle call",
                band.label
            );
            let board = m.domain_snapshot();
            assert_eq!(
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle
                ),
                (band.sel[frame], band.desired[frame], band.current[frame]),
                "{}: frame {frame} of the board's own steering moved",
                band.label
            );
            let count = band.calls[frame].1;
            let game = game.get_or_insert_with(|| {
                Game::opening_from_press_by_hand(
                    Bcd16::ZERO,
                    STEER_CODE,
                    band.calib,
                    count,
                    [false, false],
                )
            });
            if frame > 0 {
                game.tick(count, [false, false]);
            }
            let diffs = diff_fields(game.snapshot(), &board);
            assert!(
                diffs.is_empty(),
                "{}: frame {frame}: the domain steered the game differently: {diffs:?}",
                band.label
            );
            let page = page_of(&m);
            assert_eq!(
                game.page().page(),
                page.as_slice(),
                "{}: frame {frame}: the domain's page is not the board's",
                band.label
            );
            if frame + 1 == band.ports.len() {
                last_pages.push((band.label.to_string(), page));
            }
        }
    }

    // The picture has teeth on this corpus: the held barrel and the dropped barrel are
    // different bytes, so none of the page comparisons above was comparing two stills of
    // the same drawing.
    let held = &last_pages
        .iter()
        .find(|(l, _)| l == "held")
        .expect("held band")
        .1;
    let dropped = &last_pages
        .iter()
        .find(|(l, _)| l == "dropped once")
        .expect("dropped band")
        .1;
    let bytes = held
        .iter()
        .enumerate()
        .filter(|(i, b)| **b != dropped[*i])
        .count();
    assert_eq!(
        bytes, HELD_VS_DROPPED_PAGE_BYTES,
        "the moved gun stopped moving the picture by the measured number of bytes"
    );
}

/// 【P140a】The movement gate's dead band, measured from both edges.
///
/// [`crate::domain_turret_input_tests`] says the domain's rule is: compare the frame's
/// reading with `paddle_prev[paddle_num]`, treat a difference of `0`, `+1` or `-1` as "no
/// move" (flip `paddle_num` when the sel flag is still clear), and treat everything else
/// as a real move (latch the reading, drive `desired_gun_angle`, set `$42DF`). Until this
/// band the *board* had only ever been seen at difference `0`. Four edges plus a creep:
/// `-1`/`+1` stay inert, `-2`/`+2` arm, and the creep band proves the inert arm does not
/// write `paddle_prev` — because a `-1` that was silently latched would make the later
/// `-2` look like `-1` and the latch would never fire.
#[test]
fn the_dead_band_is_exactly_one_pixel_wide() {
    /// One band: where port 1 sits per frame and what the board leaves per frame.
    struct DeadBand {
        label: &'static str,
        /// `bus.paddle[1]` per frame, in the ≈250-counts-per-unit-travel scale measured by
        /// [`the_paddle_behind_the_restart_latch`] — the counts below are the board's own.
        ports: [f64; FRAMES],
        /// `(port, count)` of that frame's single `read_paddle` call, read at `$4225`.
        calls: [(u8, u8); FRAMES],
        /// `$42DF` per frame.
        sel: [u8; FRAMES],
        /// `$42E1` per frame.
        desired: [u8; FRAMES],
        /// `$42E2` per frame.
        current: [u8; FRAMES],
        /// `$42DE` per frame.
        num: [u8; FRAMES],
        /// `paddle_prev[1]` (`$42DD`) per frame. `paddle_prev[0]` stays `$34` throughout.
        prev1: [u8; FRAMES],
    }
    const FRAMES: usize = 8;
    /// Port positions in the scale above; `read_paddle_value` of these counts is
    /// `$17` (150), `$16` (152), `$18` (145), `$15` (156), `$19` (140).
    const C_150: f64 = 0.6;
    const C_152: f64 = 152.0 / 250.0;
    const C_145: f64 = 145.0 / 250.0;
    const C_156: f64 = 156.0 / 250.0;
    const C_140: f64 = 140.0 / 250.0;

    let bands = [
        // One pixel down: `$17 → $16`. Inert — and `paddle_prev[1]` still holds `$17`
        // after three reads of `$16`, which is what makes the creep band below bite.
        DeadBand {
            label: "one pixel down",
            ports: [C_150, C_150, C_150, C_150, C_152, C_152, C_152, C_152],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 152),
                (0, 0),
                (1, 152),
                (0, 0),
            ],
            sel: [0; FRAMES],
            desired: [4; FRAMES],
            current: [4; FRAMES],
            num: [0, 1, 0, 1, 0, 1, 0, 1],
            prev1: [0x17; FRAMES],
        },
        // One pixel up: the gate is symmetric, and `+1` is inert too.
        DeadBand {
            label: "one pixel up",
            ports: [C_150, C_150, C_150, C_150, C_145, C_145, C_145, C_145],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 145),
                (0, 0),
                (1, 145),
                (0, 0),
            ],
            sel: [0; FRAMES],
            desired: [4; FRAMES],
            current: [4; FRAMES],
            num: [0, 1, 0, 1, 0, 1, 0, 1],
            prev1: [0x17; FRAMES],
        },
        // Two pixels down: the first difference that arms.
        DeadBand {
            label: "two pixels down",
            ports: [C_150, C_150, C_150, C_150, C_156, C_156, C_156, C_156],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 156),
                (1, 156),
                (1, 156),
                (1, 156),
            ],
            sel: [0, 0, 0, 0, 1, 1, 1, 1],
            desired: [4, 4, 4, 4, 0x15, 0x15, 0x15, 0x15],
            current: [4, 4, 4, 4, 8, 0x0c, 0x10, 0x14],
            num: [0, 1, 0, 1, 1, 1, 1, 1],
            prev1: [0x17, 0x17, 0x17, 0x17, 0x15, 0x15, 0x15, 0x15],
        },
        DeadBand {
            label: "two pixels up",
            ports: [C_150, C_150, C_150, C_150, C_140, C_140, C_140, C_140],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 140),
                (1, 140),
                (1, 140),
                (1, 140),
            ],
            sel: [0, 0, 0, 0, 1, 1, 1, 1],
            desired: [4, 4, 4, 4, 0x19, 0x19, 0x19, 0x19],
            current: [4, 4, 4, 4, 8, 0x0c, 0x10, 0x14],
            num: [0, 1, 0, 1, 1, 1, 1, 1],
            prev1: [0x17, 0x17, 0x17, 0x17, 0x19, 0x19, 0x19, 0x19],
        },
        // The band that gives the four above their teeth: the port creeps `-1` at frame 4
        // (inert) and only `-2` *measured from the still-unwritten `$17`* at frame 6. Were
        // the inert arm to latch `$16`, the frame-6 difference would be `-1` and `$42DF`
        // would still be 0 at the end of this band.
        DeadBand {
            label: "creep past the edge",
            ports: [C_150, C_150, C_150, C_150, C_152, C_156, C_156, C_156],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 152),
                (0, 0),
                (1, 156),
                (1, 156),
            ],
            sel: [0, 0, 0, 0, 0, 0, 1, 1],
            desired: [4, 4, 4, 4, 4, 4, 0x15, 0x15],
            current: [4, 4, 4, 4, 4, 4, 8, 0x0c],
            num: [0, 1, 0, 1, 0, 1, 1, 1],
            prev1: [0x17, 0x17, 0x17, 0x17, 0x17, 0x17, 0x15, 0x15],
        },
    ];

    let mut last_pages: Vec<(String, Vec<u8>)> = Vec::new();
    for band in &bands {
        let mut m = booted_machine(0);
        m.defuse_routines(true);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, band.ports[0]);
        m.key_down(STEER_KEY);

        let mut game = Option::<Game>::None;
        for frame in 0..FRAMES {
            m.set_paddle(0, 0.0);
            m.set_paddle(1, band.ports[frame]);
            if frame == 0 {
                assert!(
                    m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
                    "{}: the steer key never reached the late-entry header",
                    band.label
                );
            } else {
                m.step();
            }
            let mut calls = Vec::new();
            while m
                .run_until(|pc| pc == COUNT_EXIT || pc == MAIN, 100_000)
                .is_ok()
            {
                if m.cpu.pc != COUNT_EXIT {
                    break;
                }
                calls.push((m.cpu.x, m.cpu.y));
                m.step();
            }
            assert_eq!(
                calls,
                vec![band.calls[frame]],
                "{}: frame {frame} is not the pinned single read_paddle call",
                band.label
            );
            let board = m.domain_snapshot();
            assert_eq!(
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev[1],
                    board.paddle_prev[0],
                ),
                (
                    band.sel[frame],
                    band.desired[frame],
                    band.current[frame],
                    band.num[frame],
                    band.prev1[frame],
                    0x34,
                ),
                "{}: frame {frame} of the board's own steering moved",
                band.label
            );
            let count = band.calls[frame].1;
            let input = sabotage_domain::machine_shape::GunInput {
                paddle_count: count,
                ..quiet_input()
            };
            let game = game.get_or_insert_with(|| {
                Game::opening_from_press_by_hand(
                    Bcd16::ZERO,
                    STEER_CODE,
                    [0, 150],
                    input.paddle_count,
                    input.paddle_buttons,
                )
            });
            if frame > 0 {
                game.tick(input.paddle_count, input.paddle_buttons);
            }
            let diffs = diff_fields(game.snapshot(), &board);
            assert!(
                diffs.is_empty(),
                "{}: frame {frame}: the domain steered the game differently: {diffs:?}",
                band.label
            );
            let page = page_of(&m);
            assert_eq!(
                game.page().page(),
                page.as_slice(),
                "{}: frame {frame}: the domain's page is not the board's",
                band.label
            );
            if frame + 1 == FRAMES {
                last_pages.push((band.label.to_string(), page));
            }
        }
    }

    let page_of_label = |label: &str| {
        last_pages
            .iter()
            .find(|(l, _)| l == label)
            .unwrap_or_else(|| panic!("no band named {label}"))
            .1
            .clone()
    };
    let differ = |a: &str, b: &str| -> usize {
        let a = page_of_label(a);
        let b = page_of_label(b);
        a.iter().enumerate().filter(|(i, v)| **v != b[*i]).count()
    };

    /// Where the two one-pixel bands' final pages differ: nowhere. The dead band is
    /// invisible on the picture axis, so the pins above are the only witness it has.
    const DEAD_BAND_PAGE_BYTES: usize = 0;
    /// Where the two armed bands' final pages differ: nowhere, because both guns ended
    /// with `current` at `$14` while their *targets* were `$15` and `$19`. The page is
    /// drawn from `$42E2`; it cannot see `$42E1`.
    const SAME_CURRENT_PAGE_BYTES: usize = 0;
    /// Where the armed band's page parts from the dead band's: 17 positions — the barrel.
    const ARMED_VS_DEAD_PAGE_BYTES: usize = 17;
    // The dead band never reached the picture at all, from either edge.
    assert_eq!(
        differ("one pixel down", "one pixel up"),
        DEAD_BAND_PAGE_BYTES,
        "a one-pixel move is supposed to be invisible on the page"
    );
    // Both armed edges end with `current` at `$14`, so the gun is drawn in the same place
    // even though the two bands' *targets* (`$15` vs `$19`) are twelve apart: the page
    // reads `$42E2`, never `$42E1`.
    assert_eq!(
        differ("two pixels down", "two pixels up"),
        SAME_CURRENT_PAGE_BYTES,
        "the page stopped agreeing with itself for two bands whose gun ended in one place"
    );
    // And once the gate fires, the picture does move.
    assert_eq!(
        differ("one pixel down", "two pixels down"),
        ARMED_VS_DEAD_PAGE_BYTES,
        "the armed band stopped reaching the picture by the measured number of bytes"
    );
}

/// 【P141a】The four-unit turn is an **upper bound**: the frame that arrives at the target
/// moves only the remainder, and the gun settles there.
///
/// [`sabotage_domain::gun_turn_step`] implements the turn as
/// `current + (desired - current).clamp(-4, 4)`, which the ledger had only ever seen in
/// unit tests — every riding corpus so far either stayed at rest or let go of the port
/// while the gun was still mid-slew ([`the_dead_band_is_exactly_one_pixel_wide`] stops at
/// `$14` with the target twelve units further on). Two bands of fifteen frames each run the
/// slew to its end: the first holds the port long enough for `$04 → $2A` to arrive (the
/// last step is `+2`, not `+4`), the second flips the target *mid-slew* so the gun has to
/// land on the new one from the other side (`$14 → $17`, `+3`). Thirty boundaries of
/// per-field and whole-page agreement, and the longest non-resting input window in the
/// ledger.
#[test]
fn the_gun_lands_on_the_target_instead_of_stepping_past_it() {
    /// One band: where port 1 sits per frame and what the board leaves per frame.
    struct SlewBand {
        label: &'static str,
        /// `bus.paddle[1]` per frame (port 0 stays parked throughout).
        ports: [f64; FRAMES],
        /// `(port, count)` of that frame's single `read_paddle` call, read at `$4225`.
        calls: [(u8, u8); FRAMES],
        /// `$42DF` per frame.
        sel: [u8; FRAMES],
        /// `$42E1` per frame.
        desired: [u8; FRAMES],
        /// `$42E2` per frame.
        current: [u8; FRAMES],
        /// `$42DE` per frame.
        num: [u8; FRAMES],
        /// `paddle_prev[1]` (`$42DD`) per frame; `paddle_prev[0]` stays `$34`.
        prev1: [u8; FRAMES],
    }
    const FRAMES: usize = 15;
    const DOWN: f64 = 0.3;

    let bands = [
        // `$04 → $2A` is 38 units, so nine frames of four plus a final frame of two.
        SlewBand {
            label: "runs to the target and lands",
            ports: [
                0.6, 0.6, 0.6, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN,
                DOWN,
            ],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
            ],
            sel: [0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            desired: [
                4, 4, 4, 4, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
            ],
            current: [
                4, 4, 4, 4, 8, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2a, 0x2a,
            ],
            num: [0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            prev1: [
                0x17, 0x17, 0x17, 0x17, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
                0x2a,
            ],
        },
        // The target flips while the gun is mid-slew: it was climbing toward `$2A` from
        // `$14` and now has to stop on `$17`, three units ahead.
        SlewBand {
            label: "target flips mid-slew",
            ports: [
                0.6, 0.6, 0.6, DOWN, DOWN, DOWN, DOWN, DOWN, 0.6, 0.6, 0.6, 0.6, 0.6, 0.6, 0.6,
            ],
            calls: [
                (1, 150),
                (0, 0),
                (1, 150),
                (0, 0),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 75),
                (1, 150),
                (1, 150),
                (1, 150),
                (1, 150),
                (1, 150),
                (1, 150),
                (1, 150),
            ],
            sel: [0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            desired: [
                4, 4, 4, 4, 0x2a, 0x2a, 0x2a, 0x2a, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17,
            ],
            current: [
                4, 4, 4, 4, 8, 0x0c, 0x10, 0x14, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17,
            ],
            num: [0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            prev1: [
                0x17, 0x17, 0x17, 0x17, 0x2a, 0x2a, 0x2a, 0x2a, 0x17, 0x17, 0x17, 0x17, 0x17, 0x17,
                0x17,
            ],
        },
    ];

    /// Frame 13 of the first band lands on `$2A` from `$28`: two units. Frame 8 of the
    /// second lands on `$17` from `$14`: three. Both are shorter than the four-unit step,
    /// which is the whole claim — a blind `+4` would have put the gun *past* the byte the
    /// paddle asked for, and the board would have drawn the barrel there.
    const FIRST_LANDING_STEP: u8 = 2;
    const SECOND_LANDING_STEP: u8 = 3;

    let mut last_pages: Vec<(String, Vec<u8>)> = Vec::new();
    for band in &bands {
        let mut m = booted_machine(0);
        m.defuse_routines(true);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, band.ports[0]);
        m.key_down(STEER_KEY);

        let mut game = Option::<Game>::None;
        for frame in 0..FRAMES {
            m.set_paddle(0, 0.0);
            m.set_paddle(1, band.ports[frame]);
            if frame == 0 {
                assert!(
                    m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
                    "{}: the steer key never reached the late-entry header",
                    band.label
                );
            } else {
                m.step();
            }
            let mut calls = Vec::new();
            while m
                .run_until(|pc| pc == COUNT_EXIT || pc == MAIN, 100_000)
                .is_ok()
            {
                if m.cpu.pc != COUNT_EXIT {
                    break;
                }
                calls.push((m.cpu.x, m.cpu.y));
                m.step();
            }
            assert_eq!(
                calls,
                vec![band.calls[frame]],
                "{}: frame {frame} is not the pinned single read_paddle call",
                band.label
            );
            let board = m.domain_snapshot();
            assert_eq!(
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev[1],
                    board.paddle_prev[0],
                ),
                (
                    band.sel[frame],
                    band.desired[frame],
                    band.current[frame],
                    band.num[frame],
                    band.prev1[frame],
                    0x34,
                ),
                "{}: frame {frame} of the board's own slewing moved",
                band.label
            );
            let count = band.calls[frame].1;
            let input = sabotage_domain::machine_shape::GunInput {
                paddle_count: count,
                ..quiet_input()
            };
            let game = game.get_or_insert_with(|| {
                Game::opening_from_press_by_hand(
                    Bcd16::ZERO,
                    STEER_CODE,
                    [0, 150],
                    input.paddle_count,
                    input.paddle_buttons,
                )
            });
            if frame > 0 {
                game.tick(input.paddle_count, input.paddle_buttons);
            }
            let diffs = diff_fields(game.snapshot(), &board);
            assert!(
                diffs.is_empty(),
                "{}: frame {frame}: the domain turned the gun differently: {diffs:?}",
                band.label
            );
            let page = page_of(&m);
            assert_eq!(
                game.page().page(),
                page.as_slice(),
                "{}: frame {frame}: the domain's page is not the board's",
                band.label
            );
            if frame + 1 == FRAMES {
                last_pages.push((band.label.to_string(), page));
            }
        }
    }

    /// Where the two settled bands' final pages differ: the barrels are twelve units
    /// apart, and this time the picture shows it — at twenty byte positions.
    const LANDED_VS_FLIPPED_PAGE_BYTES: usize = 20;

    let landed = &bands[0];
    assert_eq!(
        landed.current[13].wrapping_sub(landed.current[12]),
        FIRST_LANDING_STEP,
        "the first band's last step stopped being the remainder"
    );
    assert_eq!(
        landed.current[13], landed.desired[13],
        "the first band never settled on the byte the paddle asked for"
    );
    let flipped = &bands[1];
    assert_eq!(
        flipped.current[8].wrapping_sub(flipped.current[7]),
        SECOND_LANDING_STEP,
        "the second band's reversal stopped landing on the new target"
    );
    // Teeth for the claim above: a full four-unit step would have overshot both targets.
    assert_ne!(
        landed.current[12] + 4,
        landed.desired[13],
        "the landing band became indistinguishable from a blind four-unit step"
    );
    assert_ne!(
        flipped.current[7] + 4,
        flipped.desired[8],
        "the reversal band became indistinguishable from a blind four-unit step"
    );

    let page_of_label = |label: &str| {
        last_pages
            .iter()
            .find(|(l, _)| l == label)
            .unwrap_or_else(|| panic!("no band named {label}"))
            .1
            .clone()
    };
    let a = page_of_label("runs to the target and lands");
    let b = page_of_label("target flips mid-slew");
    let differ = a.iter().enumerate().filter(|(i, v)| **v != b[*i]).count();
    // The two bands end with the gun twelve units apart, and this time the picture says so.
    assert_eq!(
        differ, LANDED_VS_FLIPPED_PAGE_BYTES,
        "two settled guns twelve units apart stopped showing up on the page"
    );
}
/// 【P142a】Port 1 for the long pre-death ride: four frames per notch, so the movement gate
/// re-arms and the gun is nearly always slewing when the world kills the player.
pub(crate) fn steer_zigzag_port(frame: u32) -> f64 {
    match frame % 16 {
        0..=3 => 0.60,
        4..=7 => 0.30,
        8..=11 => 0.80,
        _ => 0.10,
    }
}

/// Park port 0, set port 1, leave the current frame boundary, and run one frame body while
/// counting its `read_paddle` calls. Stops at `MAIN`, or at `KEYLOOP` on a death frame.
fn ride_one_frame(m: &mut SemanticMachine, port: f64) -> (Vec<(u8, u8)>, u16) {
    m.set_paddle(0, 0.0);
    m.set_paddle(1, port);
    m.step();
    let mut calls = Vec::new();
    while m
        .run_until(
            |pc| pc == COUNT_EXIT || pc == MAIN || pc == KEYLOOP,
            200_000,
        )
        .is_ok()
    {
        if m.cpu.pc == COUNT_EXIT {
            calls.push((m.cpu.x, m.cpu.y));
            m.step();
            continue;
        }
        break;
    }
    (calls, m.cpu.pc)
}

/// 【P142a】The first death caught with the paddle axis **live**, and what the reload tail
/// does about it.
///
/// Until now every death in the ledger was reached with both paddles parked at `0.0`, so the
/// restart's re-calibration could not be told apart from "nothing happened", and the paddle
/// state at the moment of dying was always the resting one. This ride steers for 720 frames
/// and dies mid-slew.
#[test]
fn the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun() {
    /// The ride dies on this frame. Anything that moves the world's clock moves this too,
    /// and then the pins below go loud rather than quiet.
    const DEATH_FRAME: u32 = 720;
    /// The last pre-death frame whose frame body read port 0. From the next frame on the
    /// armed `$42DF` holds `paddle_num` at 1, so the axis is single-port for the rest of the
    /// life — which is what makes reading port 0 again after the restart a statement.
    const LAST_PORT0_BEFORE_DEATH: u32 = 3;
    /// `(X, $42DE)` and `(A, the normalised reading)` stopped at `$40DD` on the restart
    /// frame. `A` is `read_paddle_value(75)` = `$2A`, **not** the parked `$34` that
    /// [`the_paddle_behind_the_restart_latch`] and every other ride in the repo pinned.
    const RESTART_LATCH: (u8, u8) = (LATE_X, 0x2a);
    /// The tail's own two calibration calls, in order.
    const TAIL_CALLS: [(u8, u8); 2] = [(0, 0), (1, 75)];
    /// The restart frame's frame-body read: one call, port 1, the same count the tail got.
    const RESTART_BODY_CALL: (u8, u8) = (1, 75);
    /// `$42DF` / `$42E1` / `$42E2` / `$42DE` / `paddle_prev` on the death frame: armed, with
    /// a target twelve units ahead of a gun that was still climbing.
    const DEATH_BOARD: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    /// The same five, right after `restart_after_death` returns: wiped to the resting bytes,
    /// with a fresh calibration in `paddle_prev[1]` and the alternation handed back.
    const RESTART_BOARD: (u8, u8, u8, u8, [u8; 2]) = (0, 0x04, 0x04, 0, [0x34, 0x2a]);
    /// Where port 1 sits while the board sits in the key loop waiting for the steer key. The
    /// player *can* move the paddle on the press-fire screen; this is a harness move, not a
    /// game one — the key loop has no frame body, so the domain does not tick here.
    const PARK_PORT: f64 = 0.30;
    /// Boundaries this witness is expected to compare: 721 frames of the life (the death
    /// frame included) + 2 parked passes + the restart frame + 10 frames of the new life.
    const TOTAL_BOUNDARIES: usize = 734;

    /// One frame of the first post-restart life: what was asked of the paddle, what the
    /// board answered, and what the five paddle bytes then were.
    struct RestartBand {
        /// `bus.paddle[1]` for that frame (port 0 stays parked).
        ports: [f64; POST_FRAMES],
        /// `(port, count)` of that frame's single `read_paddle` call, read at `$4225`.
        calls: [(u8, u8); POST_FRAMES],
        sel: [u8; POST_FRAMES],
        desired: [u8; POST_FRAMES],
        current: [u8; POST_FRAMES],
        num: [u8; POST_FRAMES],
        /// `paddle_prev[1]`; `paddle_prev[0]` never leaves `$34` anywhere in this witness.
        prev1: [u8; POST_FRAMES],
    }
    const POST_FRAMES: usize = 10;
    let band = RestartBand {
        ports: [0.30, 0.60, 0.60, 0.60, 0.10, 0.10, 0.10, 0.80, 0.80, 0.80],
        calls: [
            (0, 0),
            (1, 150),
            (1, 150),
            (1, 150),
            (1, 25),
            (1, 25),
            (1, 25),
            (1, 200),
            (1, 200),
            (1, 200),
        ],
        sel: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        desired: [0x04, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x0a, 0x0a, 0x0a],
        current: [0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x18, 0x14, 0x10],
        num: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        prev1: [0x2a, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x0a, 0x0a, 0x0a],
    };

    // ── the life: steer until the board falls back into the key loop ──────────────────
    let mut m = booted_machine(0);
    m.defuse_routines(true);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(
        m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut game = Option::<Game>::None;
    let mut boundaries = 0usize;
    let mut last_port0 = 0u32;
    let mut frame = 0u32;
    let death_calls;
    loop {
        let (calls, pc) = ride_one_frame(&mut m, steer_zigzag_port(frame));
        let count = calls.last().map(|(_, c)| *c).unwrap_or(0);
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            ..quiet_input()
        };
        let game = game.get_or_insert_with(|| {
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                [0, 150],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the death frame carried something besides the latch"
            );
        } else {
            assert!(
                diffs.is_empty(),
                "frame {frame}: the domain turned the gun differently: {diffs:?}",
            );
        }
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        boundaries += 1;
        if let Some((0, _)) = calls.last() {
            last_port0 = frame;
        }
        if pc == KEYLOOP {
            death_calls = calls;
            break;
        }
        frame += 1;
        assert!(frame < 4_000, "no death inside 4,000 steering frames");
    }
    assert_eq!(
        frame, DEATH_FRAME,
        "the steering ride stopped dying on the frame it was pinned to"
    );
    assert_eq!(
        last_port0, LAST_PORT0_BEFORE_DEATH,
        "the armed ride started reading port 0 again before it died"
    );
    let board = m.domain_snapshot();
    assert_eq!(
        death_calls,
        vec![(1, 150)],
        "the death frame is not the pinned single read_paddle call"
    );
    assert_eq!(
        (
            board.paddle_sel_flag,
            board.desired_gun_angle,
            board.current_gun_angle,
            board.paddle_num,
            board.paddle_prev,
        ),
        DEATH_BOARD,
        "the player did not die mid-slew, so this witness is asking a different question"
    );

    // ── the key loop: two parked passes, page standing still, domain not ticking ──────
    m.set_paddle(0, 0.0);
    m.set_paddle(1, PARK_PORT);
    for park in 1..=2u32 {
        assert_eq!(
            m.run_frame(400_000),
            KEYLOOP,
            "park {park} left the key loop"
        );
        let game = game.as_mut().expect("game");
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "park {park}: the parked page drifted"
        );
        boundaries += 1;
    }

    // ── the steer key, the reload tail, and the restart frame ─────────────────────────
    m.key_down(STEER_KEY);
    m.step();
    let mut tail_calls = Vec::new();
    while m
        .run_until(|pc| pc == COUNT_EXIT || pc == LATE_ENTRY, 200_000)
        .is_ok()
    {
        if m.cpu.pc == COUNT_EXIT {
            tail_calls.push((m.cpu.x, m.cpu.y));
            m.step();
            continue;
        }
        break;
    }
    assert_eq!(
        tail_calls, TAIL_CALLS,
        "the reload tail stopped calibrating in the pinned order"
    );
    let latch = (m.cpu.x, m.cpu.a);
    assert_eq!(
        latch, RESTART_LATCH,
        "$40DD no longer carries the tail's second reading of a moved paddle"
    );
    // The mechanism, stated once so the `$2A` above is not a magic byte: it is the domain's
    // own normalizer applied to the count the board's busy-wait produced.
    assert_eq!(
        read_paddle_value(tail_calls[1].1),
        RESTART_LATCH.1,
        "A at $40DD is no longer the domain's own normalizer applied to the tail's count"
    );

    let mut body_calls = Vec::new();
    while m
        .run_until(|pc| pc == COUNT_EXIT || pc == MAIN, 200_000)
        .is_ok()
    {
        if m.cpu.pc == COUNT_EXIT {
            body_calls.push((m.cpu.x, m.cpu.y));
            m.step();
            continue;
        }
        break;
    }
    m.key_up();
    assert_eq!(
        body_calls,
        vec![RESTART_BODY_CALL],
        "the restart frame stopped reading the paddle once, on port 1"
    );
    let game = game.as_mut().expect("game");
    game.press_key(STEER_CODE);
    let outcome = game.restart_from_press_by_hand(
        [tail_calls[0].1, tail_calls[1].1],
        RESTART_BODY_CALL.1,
        [false, false],
    );
    assert_eq!(
        outcome,
        sabotage_domain::RestartOutcome::Restarted,
        "the domain did not restart"
    );
    let board = m.domain_snapshot();
    assert_eq!(
        diff_fields(game.snapshot(), &board),
        Vec::<String>::new(),
        "the restart frame with a live paddle left a difference behind"
    );
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "the restart frame's page is not the board's"
    );
    boundaries += 1;
    assert_eq!(
        (
            board.paddle_sel_flag,
            board.desired_gun_angle,
            board.current_gun_angle,
            board.paddle_num,
            board.paddle_prev,
        ),
        RESTART_BOARD,
        "the restart stopped wiping the gun and re-calibrating from the tail"
    );
    // The restart frame is inert the way the opening frame is inert: the frame body re-read
    // the byte the tail had just stored, so there was no difference for the gate to bite on.
    assert_eq!(
        tail_calls[1].1, RESTART_BODY_CALL.1,
        "the bus started jittering between the tail and the frame body"
    );
    assert_ne!(
        read_paddle_value(RESTART_BODY_CALL.1),
        0x34,
        "the restart frame's reading became the resting one, so its inertness proves nothing"
    );

    // ── the new life: alternation resumes, and the gun slews both ways ────────────────
    for post in 0..POST_FRAMES {
        let (calls, _pc) = ride_one_frame(&mut m, band.ports[post]);
        assert_eq!(
            calls,
            vec![band.calls[post]],
            "post-restart frame {post} is not the pinned single read_paddle call"
        );
        game.tick(calls[0].1, [false, false]);
        let board = m.domain_snapshot();
        assert_eq!(
            (
                board.paddle_sel_flag,
                board.desired_gun_angle,
                board.current_gun_angle,
                board.paddle_num,
                board.paddle_prev[1],
            ),
            (
                band.sel[post],
                band.desired[post],
                band.current[post],
                band.num[post],
                band.prev1[post],
            ),
            "post-restart frame {post} of the board's own slewing moved"
        );
        assert_eq!(
            board.paddle_prev[0], 0x34,
            "paddle_prev[0] moved off its resting byte"
        );
        assert_eq!(
            diff_fields(game.snapshot(), &board),
            Vec::<String>::new(),
            "post-restart frame {post}: the domain turned the gun differently"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "post-restart frame {post}: the domain's page is not the board's"
        );
        boundaries += 1;
    }
    assert_eq!(boundaries, TOTAL_BOUNDARIES, "the corpus changed size");

    // Teeth for the two claims that are not otherwise distinguishable from a no-op.
    // ① the wipe is not "nothing happened": the stored calibration byte really changed.
    assert_ne!(
        RESTART_BOARD.4[1], DEATH_BOARD.4[1],
        "paddle_prev survived the restart, so the tail's re-calibration is not being seen"
    );
    // ② the alternation really resumed: the new life reads port 0 on its first frame body,
    //    which the armed life had not done since frame 3.
    assert_eq!(
        band.calls[0].0, 0,
        "the new life never went back to reading port 0, so arming survived the restart"
    );
    // ③ the negative direction is being walked, and only walked: the band is let go while
    //    the gun is still four units above the target, so the negative *remainder* is still
    //    unwitnessed (candidate ① in the ledger stays open).
    const FOUR_DOWN: u8 = 0u8.wrapping_sub(4);
    let descending = band
        .current
        .windows(2)
        .filter(|w| w[1].wrapping_sub(w[0]) == FOUR_DOWN)
        .count();
    assert_eq!(
        descending, 3,
        "the new life stopped stepping the gun downwards"
    );
    assert_eq!(
        band.current[POST_FRAMES - 1].wrapping_sub(band.desired[POST_FRAMES - 1]),
        6,
        "the post-restart band landed, which this witness does not claim"
    );
}

/// Frames in each of the P143a landing bands.
const LANDING_FRAMES: usize = 36;

/// 【P143a】One frame of the walking-down band: the port, what the board answered, and where
/// the two gun bytes ended up.
struct LandingBand {
    label: &'static str,
    /// `bus.paddle[1]` per frame (port 0 stays parked).
    ports: [f64; LANDING_FRAMES],
    /// `(port, count)` of that frame's single `read_paddle` call, read at `$4225`.
    calls: [(u8, u8); LANDING_FRAMES],
    sel: [u8; LANDING_FRAMES],
    desired: [u8; LANDING_FRAMES],
    current: [u8; LANDING_FRAMES],
    num: [u8; LANDING_FRAMES],
    prev1: [u8; LANDING_FRAMES],
}

/// Where a landing happened and how far the last step actually was:
/// `(frame, current[frame] - current[frame-1])`.
const DOWN_LANDINGS: [(usize, i16); 4] = [(16, -3), (18, -1), (24, -2), (35, -2)];
const UP_LANDINGS: [(usize, i16); 2] = [(19, 3), (21, 1)];

/// 【P143a】The remainder has a **sign**: `$34→$31` is `−3`, `$2D→$2C` is `−1`, `$30→$2E` is
/// `−2`, and both bytes the paddle cannot express beyond (`$34` above, `$04` below) are
/// reached from inside the range instead of stepped through.
///
/// P141a closed the *positive* remainder (`+2`, `+3`) and left the other sign as a named gap;
/// P142a walked three full `−4` steps after a restart and let go six units short. This band
/// finishes the job: one 36-frame corpus that arms at the top clamp, lands on the clamp,
/// comes down in three short steps, goes back up onto the clamp with `+1`, and then walks all
/// the way to `$04` and stops there with `−2`.
#[test]
fn the_gun_lands_on_the_remainder_going_down_and_on_both_clamps() {
    /// The two bytes the normalizer saturates at, and therefore the two bytes the gun can be
    /// asked to reach but never pass: `$34` at rest, `$04` at the bottom of the travel (where
    /// the busy-wait's `Y` overflows into 255 counts).
    const ANGLE_TOP: u8 = 0x34;
    const ANGLE_BOTTOM: u8 = 0x04;
    /// Boundaries compared: two bands × 36 frames.
    const TOTAL_BOUNDARIES: usize = 72;
    /// Where the two bands' last pages differ: barrels `$04` against `$34`. Read this as a
    /// shape pin, not a ruler — P141a measured **20** positions for a twelve-unit gap and the
    /// full forty-eight-unit gap here measures **19**, because the barrel sprite's own pixels
    /// overlap differently near the two ends of its travel.
    const CLAMP_VS_CLAMP_PAGE_BYTES: usize = 19;

    let down = LandingBand {
        label: "down to the bottom clamp",
        ports: [
            0.60, 0.60, 0.60, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00,
            0.00, 0.00, 0.18, 1.60, 0.26, 0.21, 0.00, 0.00, 0.00, 0.225, 0.225, 1.60, 1.60, 1.60,
            1.60, 1.60, 1.60, 1.60, 1.60, 1.60, 1.60, 1.60,
        ],
        calls: [
            (1, 150),
            (0, 0),
            (1, 150),
            (0, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 45),
            (1, 255),
            (1, 65),
            (1, 52),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 56),
            (1, 56),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
            (1, 255),
        ],
        sel: [
            0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1,
        ],
        desired: [
            0x04, 0x04, 0x04, 0x04, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x31, 0x04, 0x2c, 0x2f, 0x34, 0x34, 0x34, 0x2e, 0x2e, 0x04, 0x04, 0x04,
            0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
        ],
        current: [
            0x04, 0x04, 0x04, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c,
            0x30, 0x34, 0x31, 0x2d, 0x2c, 0x2f, 0x33, 0x34, 0x34, 0x30, 0x2e, 0x2a, 0x26, 0x22,
            0x1e, 0x1a, 0x16, 0x12, 0x0e, 0x0a, 0x06, 0x04,
        ],
        num: [
            0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1,
        ],
        prev1: [
            0x17, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x31, 0x04, 0x2c, 0x2f, 0x34, 0x34, 0x34, 0x2e, 0x2e, 0x04, 0x04, 0x04,
            0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04,
        ],
    };
    let up = LandingBand {
        label: "stays on the top clamp",
        ports: [
            0.60, 0.60, 0.60, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00,
            0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00,
            0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00,
        ],
        calls: [
            (1, 150),
            (0, 0),
            (1, 150),
            (0, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
            (1, 0),
        ],
        sel: [
            0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1,
        ],
        desired: [
            0x04, 0x04, 0x04, 0x04, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
        ],
        current: [
            0x04, 0x04, 0x04, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c,
            0x30, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
        ],
        num: [
            0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1,
        ],
        prev1: [
            0x17, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
            0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34, 0x34,
        ],
    };

    let mut last_pages: Vec<(String, Vec<u8>)> = Vec::new();
    let mut boundaries = 0usize;
    for band in [&down, &up] {
        let mut m = booted_machine(0);
        m.defuse_routines(true);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, band.ports[0]);
        m.key_down(STEER_KEY);
        assert!(
            m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
            "{}: the steer key never reached the late-entry header",
            band.label
        );
        let mut game = Option::<Game>::None;
        for frame in 0..LANDING_FRAMES {
            let (calls, _pc) = ride_one_frame(&mut m, band.ports[frame]);
            assert_eq!(
                calls,
                vec![band.calls[frame]],
                "{}: frame {frame} is not the pinned single read_paddle call",
                band.label
            );
            let board = m.domain_snapshot();
            assert_eq!(
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev[1],
                    board.paddle_prev[0],
                ),
                (
                    band.sel[frame],
                    band.desired[frame],
                    band.current[frame],
                    band.num[frame],
                    band.prev1[frame],
                    0x34,
                ),
                "{}: frame {frame} of the board's own landing walk moved",
                band.label
            );
            let input = sabotage_domain::machine_shape::GunInput {
                paddle_count: calls[0].1,
                ..quiet_input()
            };
            let game = game.get_or_insert_with(|| {
                Game::opening_from_press_by_hand(
                    Bcd16::ZERO,
                    STEER_CODE,
                    [0, 150],
                    input.paddle_count,
                    input.paddle_buttons,
                )
            });
            if frame > 0 {
                game.tick(input.paddle_count, input.paddle_buttons);
            }
            let diffs = diff_fields(game.snapshot(), &board);
            assert!(
                diffs.is_empty(),
                "{}: frame {frame}: the domain landed the gun differently: {diffs:?}",
                band.label
            );
            let page = page_of(&m);
            assert_eq!(
                game.page().page(),
                page.as_slice(),
                "{}: frame {frame}: the domain's page is not the board's",
                band.label
            );
            boundaries += 1;
            if frame + 1 == LANDING_FRAMES {
                last_pages.push((band.label.to_string(), page));
            }
        }
    }
    assert_eq!(boundaries, TOTAL_BOUNDARIES, "the corpus changed size");

    // The step into each pinned landing, read back out of the pinned columns.
    for (frame, step) in DOWN_LANDINGS.iter().chain(UP_LANDINGS.iter()) {
        let from = down.current[frame - 1] as i16;
        let to = down.current[*frame] as i16;
        assert_eq!(
            to - from,
            *step,
            "frame {frame} stopped being a landing step"
        );
        assert_eq!(
            down.current[*frame], down.desired[*frame],
            "frame {frame} never settled on the byte the paddle asked for"
        );
    }
    // The teeth: a blind four-unit step would have walked past every one of those bytes, so
    // "it landed" cannot be read as "it kept turning four a frame and the band ended early".
    for (frame, _) in DOWN_LANDINGS.iter().chain(UP_LANDINGS.iter()) {
        assert_ne!(
            down.current[frame - 1].wrapping_sub(4),
            down.desired[*frame],
            "the negative landing at frame {frame} became indistinguishable from a full step"
        );
        assert_ne!(
            down.current[frame - 1] + 4,
            down.desired[*frame],
            "the landing at frame {frame} became indistinguishable from a full step"
        );
    }
    // Both clamp bytes are reached *from inside* the range: one unit short of `$34` and two
    // short of `$04`, neither of which a four-unit step could stop on.
    assert_eq!(
        down.current[20], 0x33,
        "the climb stopped one unit short of the top clamp"
    );
    assert_eq!(
        down.current[21], ANGLE_TOP,
        "the top clamp was not landed on with a remainder"
    );
    assert_eq!(
        down.current[34], 0x06,
        "the walk down stopped two units off the bottom clamp"
    );
    assert_eq!(
        down.current[35], ANGLE_BOTTOM,
        "the bottom clamp was not landed on with a remainder"
    );
    // And the gun never once sat outside the range the paddle can express.
    for band in [&down, &up] {
        assert!(
            band.current
                .iter()
                .all(|c| (ANGLE_BOTTOM..=ANGLE_TOP).contains(c)),
            "{}: the gun left the expressible range",
            band.label
        );
    }

    let page_for = |label: &str| {
        last_pages
            .iter()
            .find(|(l, _)| l == label)
            .unwrap_or_else(|| panic!("no band named {label}"))
            .1
            .clone()
    };
    let a = page_for("down to the bottom clamp");
    let b = page_for("stays on the top clamp");
    let differ = a.iter().enumerate().filter(|(i, v)| **v != b[*i]).count();
    assert_eq!(
        differ, CLAMP_VS_CLAMP_PAGE_BYTES,
        "two guns on opposite clamps stopped showing up on the page"
    );
}

/// 【P144a】The per-frame count the frame loop needs no longer has to be read off the board.
///
/// Every band above *measures* its paddle count: it defuses `read_paddle` and stops the 6502
/// at `$4225` to read Y, frame by frame. That only ever proved the **normalization** half of
/// `$4212` (count → angle). A front end that has to hand `GunInput::paddle_count` to
/// `Game::tick` still needed a machine to tell it what to feed — the same dependency the
/// whole ledger carries.
///
/// [`read_paddle_count_in_window`] models the other half: the busy-wait at `$4220` counting
/// polls until the one-shot line drops, `window / 11` because the loop's own instruction
/// shape costs eleven bus accesses a spin. This ride therefore **leaves the fused layer ON**
/// — nothing is read off the CPU at all. Each frame's count is derived from the port position
/// through `position → window → count`, and the ride still matches the board byte for byte on
/// every boundary: the first moving multi-frame band the domain has ridden with the machine
/// demoted to a page oracle.
#[test]
fn the_paddle_count_the_frame_loop_needs_no_longer_comes_from_the_board() {
    /// Port 1 for the whole ride: P141a's band-1 plan — three frames on 0.60, then held on
    /// 0.30 so the gun has a `$2a` target to land on. Port 0 parks.
    const FRAMES: usize = 20;
    const PORTS: [f64; FRAMES] = [
        0.60, 0.60, 0.60, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30, 0.30,
        0.30, 0.30, 0.30, 0.30, 0.30,
    ];
    const PORT0: f64 = 0.0;
    /// One per frame: `diff_fields` plus the whole 8,192-byte page.
    const TOTAL_BOUNDARIES: usize = 20;
    /// What the derived chain hands `Game::tick`, frame by frame. Frames 1 and 3 are `0`
    /// because `$42DE` is still flipping there and the loop is reading **port 0**: the
    /// derivation follows the board's multiplexer, not the port this test moves.
    const DERIVED_COUNTS: [u8; FRAMES] = [
        150, 0, 150, 0, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75,
    ];
    /// The six board columns those twenty feeds produce, pinned as equalities. They are
    /// P141a's band-1 columns — which is the point: a count *derived* from the position and
    /// a count *measured* out of Y leave the same bytes behind.
    const SEL: [u8; FRAMES] = [0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
    const DESIRED: [u8; FRAMES] = [
        0x04, 0x04, 0x04, 0x04, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
        0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
    ];
    const CURRENT: [u8; FRAMES] = [
        0x04, 0x04, 0x04, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2a, 0x2a,
        0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
    ];
    const NUM: [u8; FRAMES] = [0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
    const PREV1: [u8; FRAMES] = [
        0x17, 0x17, 0x17, 0x17, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
        0x2a, 0x2a, 0x2a, 0x2a, 0x2a,
    ];

    // The chain a machine-free front end would run: where the paddle is -> how long the
    // one-shot line stays high -> how many polls the loop counted. `PADDLE_SCALE` comes from
    // the bus model itself rather than being copied here.
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };

    let mut m = booted_machine(0);
    // NOTE: the fused layer stays ON for this whole ride — there is no `$4225` stop, and no
    // `m.cpu.y` read, anywhere below.
    m.set_paddle(0, PORT0);
    m.set_paddle(1, PORTS[0]);
    m.key_down(STEER_KEY);
    let mut game = Option::<Game>::None;
    let mut fed: Vec<u8> = Vec::with_capacity(FRAMES);
    let mut sel_col = [0u8; FRAMES];
    let mut des_col = [0u8; FRAMES];
    let mut cur_col = [0u8; FRAMES];
    let mut num_col = [0u8; FRAMES];
    let mut prev_col = [0u8; FRAMES];
    let mut boundaries = 0usize;
    for frame in 0..FRAMES {
        m.set_paddle(0, PORT0);
        m.set_paddle(1, PORTS[frame]);
        if frame == 0 {
            m.run_frame(400_000);
        } else {
            // Leave the frame boundary first: `run_until`/`run_frame` test before stepping.
            m.step();
            m.run_frame(400_000);
        }
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(if num_before == 1 { PORTS[frame] } else { PORT0 });
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            ..quiet_input()
        };
        let game = game.get_or_insert_with(|| {
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(PORT0), count_of(PORTS[0])],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        fed.push(count);
        let board = m.domain_snapshot();
        sel_col[frame] = board.paddle_sel_flag;
        des_col[frame] = board.desired_gun_angle;
        cur_col[frame] = board.current_gun_angle;
        num_col[frame] = board.paddle_num;
        prev_col[frame] = board.paddle_prev[1];
        assert!(
            diff_fields(game.snapshot(), &board).is_empty(),
            "frame {frame}: derived count {count} desynchronised the domain: {:?}",
            diff_fields(game.snapshot(), &board)
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: derived count {count} drew a different page"
        );
        boundaries += 1;
    }

    assert_eq!(boundaries, TOTAL_BOUNDARIES, "boundary budget");
    assert_eq!(fed, DERIVED_COUNTS, "the derived count column moved");
    assert_eq!(sel_col, SEL, "the sel column moved");
    assert_eq!(des_col, DESIRED, "the desired-angle column moved");
    assert_eq!(cur_col, CURRENT, "the gun-angle column moved");
    assert_eq!(num_col, NUM, "the paddle-num column moved");
    assert_eq!(prev_col, PREV1, "the paddle_prev[1] column moved");

    // Cross-link with the measurement this batch replaces: 150 and 75 are exactly the counts
    // P141a read out of Y at `$4225` for port 0.60 and 0.30 on this same plan, and 150 is the
    // tail reading P142a pinned. The division reproduces the board, it does not agree with
    // itself.
    assert_eq!(
        [DERIVED_COUNTS[0], DERIVED_COUNTS[4]],
        [150, 75],
        "the counts P141a/P142a measured at $4225 are no longer reproduced"
    );
    // The multiplexer tooth: frames 1 and 3 fed the **parked** port. Had the chain followed
    // the port this test moves instead of `$42DE`, those frames would have handed the frame a
    // completely different angle.
    for frame in [1usize, 3] {
        assert_ne!(
            read_paddle_value(fed[frame]),
            read_paddle_value(count_of(PORTS[frame])),
            "frame {frame} fed the port $42DE does not select"
        );
    }
    // The landing tooth, now on derived counts: a blind four-unit step from frame 12's angle
    // walks past the byte the paddle is asking for, and this ride still lands on `$2a`.
    assert_ne!(
        CURRENT[12] + 4,
        DESIRED[13],
        "frame 13 stopped being a remainder landing"
    );
    assert_eq!(CURRENT[FRAMES - 1], DESIRED[FRAMES - 1]);
}

/// Frames per band in 【P145a】.
const CLAMP_BAND_FRAMES: usize = 10;
/// Six bands (five plans plus a parked control) x ten frames, each boundary scored on both
/// axes (`diff_fields` over every field, plus the whole 8,192-byte page).
const CLAMP_BAND_TOTAL_BOUNDARIES: usize = 60;
/// A dead band has no image at either clamp — and band E is the strong form of that claim:
/// its gun really sits on `$05`, one unit off the parked `$04`, and the page does not move.
const CLAMP_DEAD_VS_PARKED_PAGE_BYTES: usize = 0;
/// The armed bottom band parks the gun on `$06`, two units out, and the page answers at 7
/// byte positions. Together with the line above that says the page's own step size at the
/// bottom clamp is the same width as the input dead band — a coincidence, not a law.
const CLAMP_ARMED_BOTTOM_PAGE_BYTES: usize = 7;
/// The armed top band was still slewing (`$1c`) when its band ended: 18 byte positions.
const CLAMP_ARMED_TOP_PAGE_BYTES: usize = 18;

/// Aim at the **middle** of a count's band: count `c` needs `window` in `[11c, 11c + 10]`
/// (P144a), and aiming at the edge lets f64 rounding drop a whole count.
fn clamp_band_port(count: u32) -> f64 {
    f64::from(11 * count + 5) / apple2_machine::bus::PADDLE_SCALE
}

/// Byte positions where two pages disagree.
fn differ_positions(a: &[u8], b: &[u8]) -> usize {
    a.iter().enumerate().filter(|(i, v)| **v != b[*i]).count()
}

/// What one clamp band leaves behind: the five input columns plus the last page.
struct ClampBandCols {
    sel: Vec<u8>,
    des: Vec<u8>,
    cur: Vec<u8>,
    num: Vec<u8>,
    prev1: Vec<u8>,
    page: Vec<u8>,
    boundaries: usize,
}

/// Ride one band (any number of frames) with the **fused layer on**: each frame's count comes out of
/// [`read_paddle_count_in_window`] (P144a) instead of a `$4225` stop, so the machine is only
/// ever asked for state and picture. Both axes are asserted per frame here, which is what
/// makes every band below a witness rather than a printout.
///
/// The band's `ports[0]` doubles as the restart tail's port-1 position, so it also picks the
/// anchor the movement gate compares against: `0.0` leaves `paddle_prev[1] = $34`, and
/// `clamp_band_port(224)` leaves `$04` — the two clamp bytes, reached without touching memory.
fn ride_clamp_band(ports: &[f64]) -> ClampBandCols {
    let frames = ports.len();
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let mut m = booted_machine(0);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, ports[0]);
    m.key_down(STEER_KEY);
    let mut game = Option::<Game>::None;
    let mut cols = ClampBandCols {
        sel: vec![0; frames],
        des: vec![0; frames],
        cur: vec![0; frames],
        num: vec![0; frames],
        prev1: vec![0; frames],
        page: Vec::new(),
        boundaries: 0,
    };
    for frame in 0..frames {
        m.set_paddle(0, 0.0);
        m.set_paddle(1, ports[frame]);
        if frame == 0 {
            m.run_frame(400_000);
        } else {
            m.step();
            m.run_frame(400_000);
        }
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(if num_before == 1 { ports[frame] } else { 0.0 });
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            ..quiet_input()
        };
        let game = game.get_or_insert_with(|| {
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(ports[0])],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert!(
            diffs.is_empty(),
            "frame {frame} of a clamp band desynchronised the domain: {diffs:?}"
        );
        let page = game.page().page().to_vec();
        assert_eq!(
            page.as_slice(),
            page_of(&m).as_slice(),
            "frame {frame} of a clamp band drew a different page"
        );
        cols.sel[frame] = board.paddle_sel_flag;
        cols.des[frame] = board.desired_gun_angle;
        cols.cur[frame] = board.current_gun_angle;
        cols.num[frame] = board.paddle_num;
        cols.prev1[frame] = board.paddle_prev[1];
        cols.page = page;
        cols.boundaries += 1;
    }
    cols
}

/// 【P145a】the dead band is still exactly one pixel wide at **both clamps**, and the clamp
/// byte itself is only ever approached from inside the band.
///
/// P140a measured the ±1 symmetry from one anchor (`$17`) and left the clamps as a named gap.
/// This band shape reaches them without poking memory: whatever port 1 sits on while the
/// restart tail runs becomes `paddle_prev[1]`, so parking the port anchors `$34` and putting
/// it on count 224 anchors `$04` — the two bytes the paddle can express but never step past
/// (P143a). From each anchor the band feeds the neighbouring byte (`±1`, the only one that
/// exists on that side) and the byte beyond it (`±2`).
///
/// Because P144a made the count derivable, this is the first dead-band batch that never
/// defuses `read_paddle`: the fused layer stays on for all sixty boundaries.
#[test]
fn the_dead_band_is_still_one_pixel_wide_at_both_clamps() {
    /// The byte plan above, as frames: park (and anchor), then move.
    const MOVE_FROM_FRAME: usize = 3;
    let c36 = clamp_band_port(36); // $33 — one off the top clamp
    let c40 = clamp_band_port(40); // $32 — two off
    let c216 = clamp_band_port(216); // $06 — two off the bottom clamp
    let c220 = clamp_band_port(220); // $05 — one off
    let c224 = clamp_band_port(224); // $04 — the bottom clamp itself (the anchor)

    let parked = ride_clamp_band(&[0.0; CLAMP_BAND_FRAMES]);
    let mut top_dead = [0.0; CLAMP_BAND_FRAMES];
    top_dead[MOVE_FROM_FRAME..].fill(c36);
    let mut top_armed = [0.0; CLAMP_BAND_FRAMES];
    top_armed[MOVE_FROM_FRAME..].fill(c40);
    let bottom_anchor = [c224; CLAMP_BAND_FRAMES];
    let mut bottom_dead = bottom_anchor;
    bottom_dead[MOVE_FROM_FRAME..].fill(c220);
    let mut bottom_armed = bottom_anchor;
    bottom_armed[MOVE_FROM_FRAME..].fill(c216);
    // Anchor `$34`, arm on `$05` (a 47-unit jump), then probe both neighbours of `$05`: `$04`
    // (down into the clamp) and `$06` (back up). Both must be dead.
    let into_clamp = ride_clamp_band(&[0.0, 0.0, c220, c220, c220, c224, c224, c224, c216, c216]);
    let top_dead = ride_clamp_band(&top_dead);
    let top_armed = ride_clamp_band(&top_armed);
    let bottom_dead = ride_clamp_band(&bottom_dead);
    let bottom_armed = ride_clamp_band(&bottom_armed);

    for band in [
        &parked,
        &top_dead,
        &top_armed,
        &bottom_dead,
        &bottom_armed,
        &into_clamp,
    ] {
        assert_eq!(band.boundaries, CLAMP_BAND_FRAMES, "band frame budget");
    }
    let total = parked.boundaries
        + top_dead.boundaries
        + top_armed.boundaries
        + bottom_dead.boundaries
        + bottom_armed.boundaries
        + into_clamp.boundaries;
    assert_eq!(total, CLAMP_BAND_TOTAL_BOUNDARIES, "boundary budget");

    // ---- the anchors really are the clamp bytes ----
    assert_eq!(parked.prev1, [0x34; CLAMP_BAND_FRAMES]);
    assert_eq!(top_dead.prev1, [0x34; CLAMP_BAND_FRAMES]);
    assert_eq!(
        bottom_dead.prev1, [0x04; CLAMP_BAND_FRAMES],
        "the bottom anchor is not the clamp byte"
    );

    // ---- ±1 at a clamp is still a small move: nothing arms, nothing is stored ----
    const FLIP: [u8; CLAMP_BAND_FRAMES] = [0, 1, 0, 1, 0, 1, 0, 1, 0, 1];
    for band in [&parked, &top_dead, &bottom_dead] {
        assert_eq!(
            band.sel, [0; CLAMP_BAND_FRAMES],
            "$42DF lifted inside a dead band"
        );
        assert_eq!(band.num, FLIP, "$42DE stopped flipping inside a dead band");
        assert_eq!(band.des, [0x04; CLAMP_BAND_FRAMES]);
        assert_eq!(band.cur, [0x04; CLAMP_BAND_FRAMES]);
    }
    // The two teeth that keep those columns from being an empty claim: had the small-move arm
    // stored the reading, `paddle_prev[1]` would carry it by now.
    assert_ne!(
        top_dead.prev1[CLAMP_BAND_FRAMES - 1],
        0x33,
        "the small-move arm wrote paddle_prev[1] at the top clamp"
    );
    assert_ne!(
        bottom_dead.prev1[CLAMP_BAND_FRAMES - 1],
        0x05,
        "the small-move arm wrote paddle_prev[1] at the bottom clamp"
    );

    // ---- ±2 at a clamp arms on the first frame the loop reads port 1 ----
    const ARMED: [u8; CLAMP_BAND_FRAMES] = [0, 0, 0, 0, 1, 1, 1, 1, 1, 1];
    for band in [&top_armed, &bottom_armed] {
        assert_eq!(
            band.sel, ARMED,
            "$42DF did not lift for a two-pixel move at a clamp"
        );
        assert_eq!(
            band.num,
            [0, 1, 0, 1, 1, 1, 1, 1, 1, 1],
            "$42DE kept flipping after arming"
        );
    }
    assert_eq!(top_armed.des[MOVE_FROM_FRAME + 1], 0x32);
    assert_eq!(top_armed.prev1[CLAMP_BAND_FRAMES - 1], 0x32);
    assert_eq!(bottom_armed.des[MOVE_FROM_FRAME + 1], 0x06);
    assert_eq!(bottom_armed.prev1[CLAMP_BAND_FRAMES - 1], 0x06);
    // Width, bracketed: 1 is inside the band (columns above), 2 is outside it (these
    // columns), at both ends of the travel. That is exactly the ±1 P140a measured at `$17`.
    assert_eq!(top_dead.sel[MOVE_FROM_FRAME + 1], 0);
    assert_eq!(bottom_dead.sel[MOVE_FROM_FRAME + 1], 0);

    // ---- arming and landing can be the same frame, and the remainder can be one unit ----
    // Bottom: anchor `$04`, arm on `$06` — `+2` in the arming frame, straight onto the target.
    assert_eq!(bottom_armed.cur[MOVE_FROM_FRAME + 1], 0x06);
    // Into the clamp: arm on `$05` from `$04` — `+1`, the smallest remainder in this ledger.
    assert_eq!(
        into_clamp.cur[2], 0x05,
        "arming from the parked angle stopped landing on the remainder"
    );
    // Both neighbours of `$05` are inside the band: the clamp byte `$04` never becomes the
    // desired angle, and neither does `$06`. The clamp is only ever approached from inside.
    assert_eq!(
        into_clamp.prev1,
        [0x34, 0x34, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05],
        "a one-pixel nudge past $05 moved the stored byte"
    );
    assert_eq!(
        into_clamp.des,
        [0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05],
        "a one-pixel nudge past $05 moved the desired angle"
    );

    // ---- the page axis: invisible at the dead width, visible one step further out ----
    assert_eq!(
        differ_positions(&top_dead.page, &parked.page),
        CLAMP_DEAD_VS_PARKED_PAGE_BYTES,
        "a dead band at the top clamp grew an image"
    );
    assert_eq!(
        differ_positions(&bottom_dead.page, &parked.page),
        CLAMP_DEAD_VS_PARKED_PAGE_BYTES,
        "a dead band at the bottom clamp grew an image"
    );
    // The strong form: this gun is *not* parked, it sits one unit away on `$05`, and the page
    // is still byte-identical to parked. So "the page cannot see it" is about the drawing's
    // own step, not about the gun having stayed put.
    assert_eq!(
        differ_positions(&into_clamp.page, &parked.page),
        CLAMP_DEAD_VS_PARKED_PAGE_BYTES,
        "the page started distinguishing $05 from $04"
    );
    assert_eq!(
        differ_positions(&bottom_armed.page, &parked.page),
        CLAMP_ARMED_BOTTOM_PAGE_BYTES,
        "the gun two units out stopped showing up"
    );
    assert_eq!(
        differ_positions(&top_armed.page, &parked.page),
        CLAMP_ARMED_TOP_PAGE_BYTES,
        "the slewing gun stopped showing up"
    );
}

/// Frames per band in 【P146a】: three anchor frames, then a 48-unit walk at four units a
/// frame, so the landing and a few settled frames fit inside the band.
const TOP_PAGE_BAND_FRAMES: usize = 20;
/// Four bands (three targets plus one that never arms) x twenty frames.
const TOP_PAGE_TOTAL_BOUNDARIES: usize = 80;
/// The frame the walk reaches `$30`; the target is reached on the next one.
const TOP_PAGE_LAND_FRAME: usize = 15;
/// The anchor every band starts from: count 48, which normalizes to `$30` — two, three and
/// four units away from the three targets, so all three arm, and far enough from `$34` that
/// the walk itself is the thing being measured.
const TOP_PAGE_ANCHOR_COUNT: u32 = 48;
/// `$34` and `$33` are the same picture. The page cannot see the top clamp byte as different
/// from one unit below it — exactly what P145a found at the bottom clamp with `$04`/`$05`.
const TOP_CLAMP_ONE_STEP_PAGE_BYTES: usize = 0;
/// Two units apart does show: 8 byte positions (`$34` vs `$32`, and `$33` vs `$32` alike).
const TOP_CLAMP_TWO_STEP_PAGE_BYTES: usize = 8;
/// A gun parked on `$04` versus one that walked to the top: 17 byte positions.
const TOP_GUN_VS_STILL_PAGE_BYTES: usize = 17;
/// The shared prefix of all three walks, byte for byte as the board left it.
const WALK_UP_TO_30: &[u8] = &[
    0x04, 0x04, 0x04, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30,
];
/// The desired angle during the three anchor frames: the gate is still asleep, so `$42E1`
/// stays where the restart put it.
const STILL_DESIRED: &[u8] = &[0x04, 0x04, 0x04, 0x04];

/// 【P146a】the page cannot tell the top clamp byte from one unit below it.
///
/// P145a found that a gun sitting on `$05` draws exactly like one on `$04`, and only `$06`
/// shows up; it left the top side unmeasured, because both of its dead bands never moved the
/// gun at all. [`the_page_cannot_tell_the_top_clamp_byte_from_one_unit_below`] walks the gun
/// all the way up to `$34`, `$33` and `$32` — three bands that differ only in which byte they
/// park on — and compares the three finished pages.
///
/// The walk itself is a second reading: every frame is `+4` until `$30`, and then the same
/// frame is `+4`, `+3` and `+2` in the three bands. P141a/P143a only ever saw a remainder
/// mid-slew; here the three cases (exact, remainder, remainder) sit side by side.
#[test]
fn the_page_cannot_tell_the_top_clamp_byte_from_one_unit_below() {
    let anchor = clamp_band_port(TOP_PAGE_ANCHOR_COUNT);
    let plan_for = |target: f64| {
        let mut plan = [target; TOP_PAGE_BAND_FRAMES];
        plan[..3].fill(anchor);
        plan
    };
    let still = ride_clamp_band(&[anchor; TOP_PAGE_BAND_FRAMES]);
    let top = ride_clamp_band(&plan_for(0.0)); // count 0 -> $34
    let one_below = ride_clamp_band(&plan_for(clamp_band_port(36))); // -> $33
    let two_below = ride_clamp_band(&plan_for(clamp_band_port(40))); // -> $32

    for band in [&still, &top, &one_below, &two_below] {
        assert_eq!(band.boundaries, TOP_PAGE_BAND_FRAMES, "band frame budget");
    }
    assert_eq!(
        still.boundaries + top.boundaries + one_below.boundaries + two_below.boundaries,
        TOP_PAGE_TOTAL_BOUNDARIES,
        "boundary budget"
    );

    // ---- the fixture really anchors $30, and nothing arms while the port holds ----
    assert_eq!(
        still.prev1, [0x30; TOP_PAGE_BAND_FRAMES],
        "the anchor byte is not the one this band was designed around"
    );
    assert_eq!(
        still.sel, [0; TOP_PAGE_BAND_FRAMES],
        "holding the anchor armed the gate"
    );
    assert_eq!(still.cur, [0x04; TOP_PAGE_BAND_FRAMES]);

    // ---- all three walks are the same walk until the last step ----
    for band in [&top, &one_below, &two_below] {
        assert_eq!(
            &band.des[..STILL_DESIRED.len()],
            STILL_DESIRED,
            "the desired angle moved before the gate armed"
        );
        assert_eq!(
            &band.cur[..TOP_PAGE_LAND_FRAME],
            WALK_UP_TO_30,
            "the walk up stopped being four units a frame"
        );
        assert_eq!(
            &band.prev1[..4],
            &[0x30, 0x30, 0x30, 0x30][..],
            "paddle_prev[1] was written before the arming frame"
        );
        assert_eq!(
            band.sel,
            [0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            "the gate armed on a different frame"
        );
    }
    assert_eq!(&top.cur[TOP_PAGE_LAND_FRAME..], &[0x34; 5][..]);
    assert_eq!(&one_below.cur[TOP_PAGE_LAND_FRAME..], &[0x33; 5][..]);
    assert_eq!(&two_below.cur[TOP_PAGE_LAND_FRAME..], &[0x32; 5][..]);
    assert_eq!(&top.prev1[4..], &[0x34; 16][..]);
    assert_eq!(&one_below.prev1[4..], &[0x33; 16][..]);
    assert_eq!(&two_below.prev1[4..], &[0x32; 16][..]);

    // The teeth on the last step: one band walks the full four onto the clamp byte, the other
    // two stop short of a blind four-unit step. Same frame, three different remainders.
    assert_eq!(
        top.cur[TOP_PAGE_LAND_FRAME - 1] + 4,
        top.des[TOP_PAGE_LAND_FRAME],
        "the exact landing stopped being a full four-unit step"
    );
    for band in [&one_below, &two_below] {
        assert_ne!(
            band.cur[TOP_PAGE_LAND_FRAME - 1] + 4,
            band.des[TOP_PAGE_LAND_FRAME],
            "the last frame stopped being a remainder landing"
        );
    }

    // ---- and the page axis at the top clamp ----
    assert_eq!(
        differ_positions(&one_below.page, &top.page),
        TOP_CLAMP_ONE_STEP_PAGE_BYTES,
        "the page started distinguishing $34 from $33"
    );
    assert_eq!(
        differ_positions(&two_below.page, &top.page),
        TOP_CLAMP_TWO_STEP_PAGE_BYTES,
        "a gun two units off the top clamp stopped showing up"
    );
    assert_eq!(
        differ_positions(&two_below.page, &one_below.page),
        TOP_CLAMP_TWO_STEP_PAGE_BYTES,
        "the page's step size at the top stopped being one unit"
    );
    assert_eq!(
        differ_positions(&top.page, &still.page),
        TOP_GUN_VS_STILL_PAGE_BYTES,
        "a gun at the top and a gun parked at $04 stopped being distinguishable"
    );
    assert_eq!(
        differ_positions(&one_below.page, &still.page),
        TOP_GUN_VS_STILL_PAGE_BYTES,
        "the $33 gun is not the same picture as the $34 gun, relative to parked"
    );
}
/// Ride one frame with the **fused layer on** and report the PC the frame body ended on
/// (`MAIN`, or `KEYLOOP` on a death frame). Unlike [`ride_one_frame`] this never stops at
/// [`COUNT_EXIT`], so the caller cannot see a single CPU register for the frame it is about
/// to steer.
pub(crate) fn ride_life_frame_fused(m: &mut SemanticMachine, port: f64) -> u16 {
    m.set_paddle(0, 0.0);
    m.set_paddle(1, port);
    m.step();
    let _ = m.run_until(|pc| pc == MAIN || pc == KEYLOOP, 400_000);
    m.cpu.pc
}

/// 【P147a】a whole life — steering, dying, the key loop, the reload tail, and a new life —
/// fed **only** by [`read_paddle_count_in_window`].
///
/// [`the_reload_tail_re_calibrates_the_paddle_and_wipes_the_gun`] is the repo's widest
/// paddle witness: 734 frame boundaries, a death mid-slew, a restart, a second life. It was
/// also the most instrumented ride in the crate. It defused the fused read layer so that
/// `$4225` could be stopped on, and it fed the domain the count it read there — plus `X` and
/// `A` for the tail and the latch, and a hardcoded `[0, 150]` for the opening. So that
/// witness proved the domain's *movement gate* against the board; it did not prove that the
/// board was the source of the domain's input.
///
/// This is the same ride with the instrumentation taken away: the fused layer stays **on**
/// for all 734 boundaries, there is no `$4225` stop, and every count the domain is fed comes
/// out of the port position through the domain's own reading model — the port itself comes
/// out of the domain's [`DomainSnapshot::paddle_num`], never out of `$42DE`. The paddle axis
/// is now closed end to end: `position → bus window → count → normalized angle → gate`, with
/// the machine kept only as the page and state oracle it should have been.
///
/// The cross-link is the point: the `(port, count)` pairs P142a *measured* at `$4225` are
/// reproduced here byte for byte by pairs that were never measured anywhere — the tail's, the
/// restart body's, the death frame's, and all ten of the new life's.
#[test]
fn a_whole_life_rides_on_derived_counts_alone() {
    /// Where port 1 sits while the board waits in the key loop. Same harness move as P142a:
    /// the key loop has no frame body, so the domain does not tick here, but the position is
    /// what the reload tail will read when the steer key arrives.
    const PARK_PORT: f64 = 0.30;
    const POST_FRAMES: usize = 10;

    // Everything below is what P142a wrote down after stopping at `$4225`. Here it is the
    // cross-link target, and nothing in the ride reads a CPU register to produce it.
    /// --- P142a's pins, restated here as the cross-link target. Both witnesses write them
    /// by hand on purpose: if the two lists ever disagree, one of them is measuring a
    /// different board.
    const DEATH_FRAME_P142A: u32 = 720;
    const LAST_PORT0_P142A: u32 = 3;
    const RESTART_LATCH_P142A: (u8, u8) = (LATE_X, 0x2a);
    const TAIL_CALLS_P142A: [(u8, u8); 2] = [(0, 0), (1, 75)];
    const RESTART_BODY_CALL_P142A: (u8, u8) = (1, 75);
    const DEATH_BOARD_P142A: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    const RESTART_BOARD_P142A: (u8, u8, u8, u8, [u8; 2]) = (0, 0x04, 0x04, 0, [0x34, 0x2a]);
    const BOUNDARIES_P142A: usize = 734;
    /// ★【P178a】How many times the two `$C000` latches are held against each other across
    /// those 734 boundaries: twice on every frame the session already exists for, once on the
    /// frame it is built on, once per parked pass, once when the hand arms the restart press,
    /// once after the restart frame, and twice per frame of the new life.
    const LATCH_BYTE_CHECKS: usize = 1_465;

    /// The new life's port plan, and the `(port, count)` column P142a measured for it.
    const POST_PORTS: [f64; POST_FRAMES] =
        [0.30, 0.60, 0.60, 0.60, 0.10, 0.10, 0.10, 0.80, 0.80, 0.80];
    const POST_CALLS_MEASURED_BY_P142A: [(u8, u8); POST_FRAMES] = [
        (0, 0),
        (1, 150),
        (1, 150),
        (1, 150),
        (1, 25),
        (1, 25),
        (1, 25),
        (1, 200),
        (1, 200),
        (1, 200),
    ];
    /// The first six and last six frames of the life itself, same form. These are the only
    /// parts of the 721-frame column worth pinning; the middle is the same four-port cycle.
    const LIFE_HEAD: [(u8, u8); 6] = [(1, 150), (0, 0), (1, 150), (0, 0), (1, 75), (1, 75)];
    const LIFE_TAIL: [(u8, u8); 6] = [(1, 200), (1, 25), (1, 25), (1, 25), (1, 25), (1, 150)];
    /// The opening frame's calibration pair, which P142a hardcoded as `[0, 150]`.
    const OPENING_COUNTS_MEASURED_BY_P142A: [u8; 2] = [0, 150];

    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    // Which port the frame body is about to read, according to the **domain's** copy of the
    // alternation. If the two models ever disagree about `$42DE`, the count fed here is the
    // count for the wrong port and the differential goes loud on that same frame.
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };

    let mut m = booted_machine(0);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(
        m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut game = Option::<Game>::None;
    let mut boundaries = 0usize;
    // ★【P178a】How many times the two latches were held against each other, pinned at the end
    // so "every boundary" stays a number rather than a claim.
    let mut latch_checks = 0usize;
    let mut life_pairs = Vec::new();
    let mut last_port0 = 0u32;
    let mut frame = 0u32;
    let mut death_pair = None;
    loop {
        let port = steer_zigzag_port(frame);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let pair = (num_before, count_of(port_for(num_before, port)));
        // One hand, two latches: from frame 1 on each side is asked what its **own** `$C000`
        // answers, and the two bytes are compared before anything runs. Nothing hands the
        // domain a keyboard byte any more. (Frame 0 has no session yet — the opening press
        // *is* the construction — so its comparison runs after the frame.)
        let asked = if let Some(g) = game.as_ref() {
            let domain_byte = g.keyboard_reading();
            let board_byte = m.key_latch_byte();
            assert_eq!(
                domain_byte, board_byte,
                "frame {frame}: the domain's latch reads {domain_byte:#04x} where the board's \
                 reads {board_byte:#04x}"
            );
            latch_checks += 1;
            Some(domain_byte)
        } else {
            None
        };
        let pc = ride_life_frame_fused(&mut m, port);
        let game = game.get_or_insert_with(|| {
            // ★【P180a】The opening names no `$C000` byte at all: the press, the two calibration
            // counts, and the frame's paddle half. The restart frame's body reads the latch.
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                pair.1,
                [false, false],
            )
        });
        if let Some(asked) = asked {
            // The frame body runs on the byte the latch just reported, not on a paraphrase of it.
            let ran = game.tick(pair.1, [false, false]);
            assert_eq!(
                ran.keyboard, asked,
                "frame {frame}: the frame did not run on the latch the domain reported"
            );
        }
        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "frame {frame}: after the frame body the two latches disagree — one side cleared a \
             strobe at `$4173` that the other kept"
        );
        latch_checks += 1;
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the death frame carried something besides the latch"
            );
            death_pair = Some(pair);
        } else {
            assert!(
                diffs.is_empty(),
                "frame {frame}: a derived count steered the gun differently: {diffs:?}",
            );
        }
        boundaries += 1;
        life_pairs.push(pair);
        if pair.0 == 0 {
            last_port0 = frame;
        }
        if pc == KEYLOOP {
            break;
        }
        frame += 1;
        assert!(frame < 4_000, "no death inside 4,000 steering frames");
    }
    assert_eq!(
        frame, DEATH_FRAME_P142A,
        "the same port plan stopped dying on the frame P142a pinned it to"
    );
    assert_eq!(
        last_port0, LAST_PORT0_P142A,
        "the derived alternation lost port 0 at a different frame than the board did"
    );
    assert_eq!(
        life_pairs[..LIFE_HEAD.len()],
        LIFE_HEAD,
        "the head of the life's derived (port, count) column moved"
    );
    assert_eq!(
        life_pairs[life_pairs.len() - LIFE_TAIL.len()..],
        LIFE_TAIL,
        "the tail of the life's derived (port, count) column moved"
    );
    let board = m.domain_snapshot();
    assert_eq!(
        (
            board.paddle_sel_flag,
            board.desired_gun_angle,
            board.current_gun_angle,
            board.paddle_num,
            board.paddle_prev,
        ),
        DEATH_BOARD_P142A,
        "the player did not die mid-slew, so this witness is asking a different question"
    );
    // The death frame's pair, against the one P142a measured at `$4225`.
    assert_eq!(
        vec![death_pair.expect("the ride never recorded a death frame")],
        vec![(1, 150)],
        "the derived death-frame pair is no longer the one the board actually used"
    );

    // ── the key loop: two parked passes, page standing still, domain not ticking ──────
    m.set_paddle(0, 0.0);
    m.set_paddle(1, PARK_PORT);
    for park in 1..=2u32 {
        assert_eq!(
            m.run_frame(400_000),
            KEYLOOP,
            "park {park} left the key loop"
        );
        let game = game.as_mut().expect("game");
        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "park {park}: the death frame's `$4173` plus warm init's `$4041` should leave both \
             latches answering the bare code"
        );
        latch_checks += 1;
        // The parked pass on the hand's side: the accepted key's strobe is long spent, so the
        // loop reads a code without bit 7, re-enters itself, and writes nothing.
        assert_eq!(
            game.restart_from_press_by_hand([0, 0], 0, [false, false]),
            sabotage_domain::RestartOutcome::StillWaiting,
            "park {park}: a pass with no press opened a life"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "park {park}: the parked page drifted"
        );
        boundaries += 1;
    }

    // ── the steer key, the reload tail, and the restart frame ─────────────────────────
    // A **new** press opens the next life, and each side arms its own latch with it.
    m.key_down(STEER_KEY);
    game.as_mut().expect("game").press_key(STEER_CODE);
    assert_eq!(
        game.as_ref().expect("game").keyboard_reading(),
        m.key_latch_byte(),
        "the press did not arm the two latches alike"
    );
    latch_checks += 1;
    m.step();
    assert!(
        m.run_until(|pc| pc == LATE_ENTRY, 200_000).is_ok(),
        "the reload tail never reached its latch with the fused layer on"
    );
    // The tail reads port 0, then port 1. Both positions are set by this harness, so both
    // counts are derived — and they must still be the pair P142a measured.
    let tail = [(0u8, count_of(0.0)), (1, count_of(PARK_PORT))];
    assert_eq!(
        tail, TAIL_CALLS_P142A,
        "the derived tail pair is no longer the pair the tail performed"
    );
    // The latch is the one CPU read left in this witness, and it is an oracle, not an input:
    // the derivation predicts it before looking.
    assert_eq!(
        (m.cpu.x, m.cpu.a),
        RESTART_LATCH_P142A,
        "$40DD no longer carries the tail's second reading of a moved paddle"
    );
    assert_eq!(
        read_paddle_value(tail[1].1),
        RESTART_LATCH_P142A.1,
        "the derived tail count no longer predicts the latch byte"
    );
    let num_before = game.as_ref().expect("game").snapshot().paddle_num;
    let body_pair = (num_before, count_of(port_for(num_before, PARK_PORT)));
    assert!(
        m.run_until(|pc| pc == MAIN, 200_000).is_ok(),
        "the restart frame body never began"
    );
    m.key_up();
    assert_eq!(
        vec![body_pair],
        vec![RESTART_BODY_CALL_P142A],
        "the derived restart-frame pair is no longer the read the frame body performed"
    );
    let game = game.as_mut().expect("game");
    // No `keyboard:` argument any more — ★【P180a】not even as part of a `GunInput`: this pass
    // reads the session's own latch at `$4044`'s moment (before `$404B` spends the strobe), and
    // the restart frame's body reads the bare code the latch is left holding.
    let outcome =
        game.restart_from_press_by_hand([tail[0].1, tail[1].1], body_pair.1, [false, false]);
    assert_eq!(
        outcome,
        sabotage_domain::RestartOutcome::Restarted,
        "the domain did not restart"
    );
    let board = m.domain_snapshot();
    assert_eq!(
        diff_fields(game.snapshot(), &board),
        Vec::<String>::new(),
        "the restart frame with a live paddle left a difference behind"
    );
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "the restart frame's page is not the board's"
    );
    assert_eq!(
        game.keyboard_reading(),
        m.key_latch_byte(),
        "the restart frame spent the press on one side only"
    );
    latch_checks += 1;
    boundaries += 1;
    assert_eq!(
        (
            board.paddle_sel_flag,
            board.desired_gun_angle,
            board.current_gun_angle,
            board.paddle_num,
            board.paddle_prev,
        ),
        RESTART_BOARD_P142A,
        "the restart stopped wiping the gun and re-calibrating from the tail"
    );

    // ── the new life: alternation resumes, and the gun slews both ways ────────────────
    let mut post_pairs = Vec::new();
    for (post, &pos) in POST_PORTS.iter().enumerate() {
        let num_before = game.snapshot().paddle_num;
        let pair = (num_before, count_of(port_for(num_before, pos)));
        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "post-restart frame {post}: the two latches disagree before the frame runs"
        );
        latch_checks += 1;
        ride_life_frame_fused(&mut m, pos);
        game.tick(pair.1, [false, false]);
        let board = m.domain_snapshot();
        assert_eq!(
            diff_fields(game.snapshot(), &board),
            Vec::<String>::new(),
            "post-restart frame {post}: the domain turned the gun differently"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "post-restart frame {post}: the domain's page is not the board's"
        );
        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "post-restart frame {post}: the two latches disagree after the frame"
        );
        latch_checks += 1;
        assert_eq!(
            board.paddle_prev[0], 0x34,
            "paddle_prev[0] moved off its resting byte"
        );
        post_pairs.push(pair);
        boundaries += 1;
    }
    assert_eq!(
        post_pairs, POST_CALLS_MEASURED_BY_P142A,
        "the new life's derived column is no longer the column P142a measured"
    );
    assert_eq!(boundaries, BOUNDARIES_P142A, "the corpus changed size");
    assert_eq!(
        latch_checks, LATCH_BYTE_CHECKS,
        "the keyboard half of this ride is no longer compared at every boundary it crosses"
    );

    // Teeth, so that "identical to P142a" cannot be satisfied by a ride that never steered.
    // ① the derivation is not a constant: the same function returns three different counts
    //    for the three ports this ride actually uses.
    assert_eq!(
        [
            count_of(0.0),
            count_of(0.10),
            count_of(0.60),
            count_of(0.80)
        ],
        [0, 25, 150, 200],
        "the reading model stopped discriminating between port positions"
    );
    // ② the opening calibration is derived, and it is still the pair P142a hardcoded.
    assert_eq!(
        [count_of(0.0), count_of(steer_zigzag_port(0))],
        OPENING_COUNTS_MEASURED_BY_P142A,
        "the derived opening pair moved off P142a's hardcoded one"
    );
    // ③ the ride really steered: the derived column contains both clamps' neighbours and a
    //    port-0 read, so neither axis collapsed to "the paddle sat still".
    assert!(
        post_pairs.iter().any(|(port, _)| *port == 0),
        "the new life never went back to reading port 0, so arming survived the derivation"
    );
    assert_ne!(
        read_paddle_value(body_pair.1),
        0x34,
        "the restart frame's reading became the resting one, so its inertness proves nothing"
    );
}

/// 【P148a】two deaths in a row, a third life, and still not one count taken off the CPU.
///
/// [`a_whole_life_rides_on_derived_counts_alone`] closed one life. The ledger's open item was
/// the *second* one: every witness in this file dies exactly once, so "the restart wipes the
/// gun and re-calibrates from the tail" had never been seen happening twice, and nothing in
/// the corpus said whether the board asks for the steer key again after a second death or
/// shows a game-over screen instead.
///
/// The same derived-count ride answers that. Port 1 keeps the [`steer_zigzag_port`] cycle
/// running across the boundary, so the second life is steered by the plan the player was
/// already using: it dies **again**, 1,017 frames later, armed and mid-slew. Total corpus
/// 1,754 boundaries (life 1 + parks + restart + life 2 + parks + restart + ten frames of life
/// 3), fused layer on throughout, no `$4225` stop, `diff_fields` empty on every boundary
/// except the two death frames' standing口径, and the page byte-identical on all of them.
///
/// ★ What the second restart adds: it is **indistinguishable from the first**. Same tail pair
/// `(0,0)/(1,75)` derived from the same parked ports, same `X`/`A` latch, same five board
/// bytes afterwards — and the ten frames that follow come out byte-identical to the column
/// P142a measured for the life *after the first* death. The wipe and the re-calibration are
/// not "the thing that happens once", and the world has not moved underneath them: `$42E0`
/// and the score are still `0` after 1,754 boundaries.
#[test]
fn a_second_death_and_the_third_life_also_run_on_derived_counts() {
    /// Where port 1 sits while the board waits for the steer key, both times.
    const PARK_PORT: f64 = 0.30;
    const POST_FRAMES: usize = 10;

    /// --- P142a's / P147a's pins for the **first** death, restated as anchors.
    const DEATH_FRAME_FIRST: u32 = 720;
    const DEATH_BOARD_FIRST: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    const RESTART_BOARD: (u8, u8, u8, u8, [u8; 2]) = (0, 0x04, 0x04, 0, [0x34, 0x2a]);
    const RESTART_LATCH: (u8, u8) = (LATE_X, 0x2a);
    const TAIL_CALLS: [(u8, u8); 2] = [(0, 0), (1, 75)];
    const RESTART_BODY_CALL: (u8, u8) = (1, 75);
    /// What P147a's one-life ride compared (721 + 2 parks + restart + 10 = 734): this ride is
    /// that corpus with a second death spliced in, and 721 + 2 + 1 of it is walked here too.
    const BOUNDARIES_FIRST_LIFE: usize = 734;
    /// Boundaries before the third life starts: life 1 (721) + 2 parks + restart, then life 2
    /// (1,017) + 2 parks + restart.
    const BOUNDARIES_BEFORE_THIRD_LIFE: usize = 724 + 1_017 + 3;

    /// ★ The second death: same steering plan, 1,017 frames later, still armed and slewing
    /// (`$42DF = 1`, and `current` still 21 units away from `desired` the other way).
    const DEATH_FRAME_SECOND: u32 = 1737;
    const DEATH_BOARD_SECOND: (u8, u8, u8, u8, [u8; 2]) = (1, 0x0a, 0x1f, 1, [0x34, 0x0a]);
    /// The new life's port plan, and the column P142a measured off the CPU for the life after
    /// the **first** death. Here it is what the life after the **second** death produces.
    const POST_PORTS: [f64; POST_FRAMES] =
        [0.30, 0.60, 0.60, 0.60, 0.10, 0.10, 0.10, 0.80, 0.80, 0.80];
    const POST_COLS_MEASURED_BY_P142A: [(u8, u8); POST_FRAMES] = [
        (0, 0),
        (1, 150),
        (1, 150),
        (1, 150),
        (1, 25),
        (1, 25),
        (1, 25),
        (1, 200),
        (1, 200),
        (1, 200),
    ];
    const POST_DESIRED: [u8; POST_FRAMES] =
        [0x04, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x0a, 0x0a, 0x0a];
    const POST_CURRENT: [u8; POST_FRAMES] =
        [0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x18, 0x14, 0x10];
    const POST_PREV1: [u8; POST_FRAMES] =
        [0x2a, 0x17, 0x17, 0x17, 0x34, 0x34, 0x34, 0x0a, 0x0a, 0x0a];
    /// ... plus the ten frames of the third life: the widest paddle corpus in the repo.
    const TOTAL_BOUNDARIES: usize = BOUNDARIES_BEFORE_THIRD_LIFE + POST_FRAMES;

    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    // Which port the frame body is about to read, according to the domain's own alternation.
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };

    let mut m = booted_machine(0);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(
        m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut game = Option::<Game>::None;
    let mut boundaries = 0usize;
    let mut frame = 0u32;
    for death in 0..2usize {
        // ── a life: steer until the board falls back into the key loop ────────────────
        let death_frame;
        let death_board;
        loop {
            let port = steer_zigzag_port(frame);
            let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
            let pair = (num_before, count_of(port_for(num_before, port)));
            let pc = ride_life_frame_fused(&mut m, port);
            let input = sabotage_domain::machine_shape::GunInput {
                paddle_count: pair.1,
                ..quiet_input()
            };
            let game = game.get_or_insert_with(|| {
                Game::opening_from_press_by_hand(
                    Bcd16::ZERO,
                    STEER_CODE,
                    [count_of(0.0), count_of(steer_zigzag_port(0))],
                    input.paddle_count,
                    input.paddle_buttons,
                )
            });
            if frame > 0 {
                game.tick(input.paddle_count, input.paddle_buttons);
            }
            let board = m.domain_snapshot();
            let diffs = diff_fields(game.snapshot(), &board);
            assert_eq!(
                game.page().page(),
                page_of(&m).as_slice(),
                "death {death}, frame {frame}: the domain's page is not the board's"
            );
            assert_eq!(
                board.difficulty, 0,
                "death {death}, frame {frame}: this corpus is no longer the difficulty-0 shape"
            );
            boundaries += 1;
            if pc == KEYLOOP {
                assert_eq!(
                    diffs,
                    Vec::<String>::new(),
                    "death {death}, frame {frame}: the death frame carried something besides the latch"
                );
                death_frame = frame;
                death_board = (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev,
                );
                break;
            }
            assert!(
                diffs.is_empty(),
                "death {death}, frame {frame}: a derived count steered the gun differently: {diffs:?}",
            );
            frame += 1;
            assert!(
                frame < 6_000,
                "no second death inside 6,000 steering frames"
            );
        }
        match death {
            0 => {
                assert_eq!(
                    death_frame, DEATH_FRAME_FIRST,
                    "the first death moved off the frame P142a pinned"
                );
                assert_eq!(
                    death_board, DEATH_BOARD_FIRST,
                    "the first death stopped happening mid-slew"
                );
            }
            _ => {
                assert_eq!(
                    death_frame, DEATH_FRAME_SECOND,
                    "the second death moved, so the second life is no longer this long"
                );
                assert_eq!(
                    death_board, DEATH_BOARD_SECOND,
                    "the player did not die armed and slewing the second time either"
                );
                // Teeth: this is a second death, not the first one printed twice.
                assert_ne!(
                    death_frame, DEATH_FRAME_FIRST,
                    "the second life died on the first life's frame"
                );
                assert_ne!(
                    death_board, DEATH_BOARD_FIRST,
                    "the two deaths left the same five bytes, so one of them is not being seen"
                );
            }
        }

        // ── the key loop, twice, after **both** deaths ────────────────────────────────
        // Teeth for the question this batch exists to answer: after the second death the
        // board still parks in the key loop and still waits for the steer key, i.e. there is
        // no game-over screen in the way yet.
        m.set_paddle(0, 0.0);
        m.set_paddle(1, PARK_PORT);
        for park in 1..=2u32 {
            assert_eq!(
                m.run_frame(400_000),
                KEYLOOP,
                "death {death}, park {park}: the board stopped waiting for the steer key"
            );
            let game = game.as_mut().expect("game");
            assert_eq!(
                game.page().page(),
                page_of(&m).as_slice(),
                "death {death}, park {park}: the parked page drifted"
            );
            boundaries += 1;
        }

        // ── the steer key, the reload tail, and the restart frame ─────────────────────
        m.key_down(STEER_KEY);
        m.step();
        assert!(
            m.run_until(|pc| pc == LATE_ENTRY, 200_000).is_ok(),
            "death {death}: the reload tail never reached its latch"
        );
        let tail = [(0u8, count_of(0.0)), (1, count_of(PARK_PORT))];
        assert_eq!(
            tail, TAIL_CALLS,
            "death {death}: the derived tail pair is no longer the pair the tail performed"
        );
        assert_eq!(
            (m.cpu.x, m.cpu.a),
            RESTART_LATCH,
            "death {death}: $40DD no longer carries the tail's second reading"
        );
        assert_eq!(
            read_paddle_value(tail[1].1),
            RESTART_LATCH.1,
            "death {death}: the derived tail count no longer predicts the latch byte"
        );
        let num_before = game.as_ref().expect("game").snapshot().paddle_num;
        let body_pair = (num_before, count_of(port_for(num_before, PARK_PORT)));
        assert!(
            m.run_until(|pc| pc == MAIN, 200_000).is_ok(),
            "death {death}: the restart frame body never began"
        );
        m.key_up();
        assert_eq!(
            vec![body_pair],
            vec![RESTART_BODY_CALL],
            "death {death}: the derived restart-frame pair moved"
        );
        let game = game.as_mut().expect("game");
        game.press_key(STEER_CODE);
        let outcome =
            game.restart_from_press_by_hand([tail[0].1, tail[1].1], body_pair.1, [false, false]);
        assert_eq!(
            outcome,
            sabotage_domain::RestartOutcome::Restarted,
            "death {death}: the domain did not restart"
        );
        let board = m.domain_snapshot();
        assert_eq!(
            diff_fields(game.snapshot(), &board),
            Vec::<String>::new(),
            "death {death}: the restart frame left a difference behind"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "death {death}: the restart frame's page is not the board's"
        );
        assert_eq!(
            (
                board.paddle_sel_flag,
                board.desired_gun_angle,
                board.current_gun_angle,
                board.paddle_num,
                board.paddle_prev,
            ),
            RESTART_BOARD,
            "death {death}: the restart stopped wiping the gun the same way"
        );
        // The wipe is visible against whichever death preceded it: the stored calibration byte
        // is the tail's, not the one the life died holding.
        assert_ne!(
            RESTART_BOARD.4[1], death_board.4[1],
            "death {death}: paddle_prev survived the restart"
        );
        boundaries += 1;
        frame += 1;
    }
    assert_eq!(
        boundaries, BOUNDARIES_BEFORE_THIRD_LIFE,
        "the corpus up to the third life changed size"
    );
    assert_eq!(
        BOUNDARIES_FIRST_LIFE - POST_FRAMES + 1_017 + 3,
        BOUNDARIES_BEFORE_THIRD_LIFE,
        "this ride is no longer P147a's life plus one more death"
    );

    // ── the third life: the same column the first restart produced ────────────────────
    let mut post_pairs = Vec::new();
    for (post, &pos) in POST_PORTS.iter().enumerate() {
        let num_before = game.as_ref().expect("game").snapshot().paddle_num;
        let pair = (num_before, count_of(port_for(num_before, pos)));
        ride_life_frame_fused(&mut m, pos);
        let game = game.as_mut().expect("game");
        game.tick(pair.1, [false, false]);
        let board = m.domain_snapshot();
        assert_eq!(
            diff_fields(game.snapshot(), &board),
            Vec::<String>::new(),
            "third-life frame {post}: the domain turned the gun differently"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "third-life frame {post}: the domain's page is not the board's"
        );
        assert_eq!(
            (
                board.desired_gun_angle,
                board.current_gun_angle,
                board.paddle_prev[1],
            ),
            (POST_DESIRED[post], POST_CURRENT[post], POST_PREV1[post],),
            "third-life frame {post} of the board's own slewing moved"
        );
        assert_eq!(
            board.paddle_prev[0], 0x34,
            "paddle_prev[0] moved off its resting byte"
        );
        assert_eq!(
            board.difficulty, 0,
            "third-life frame {post}: the second restart moved the difficulty byte"
        );
        post_pairs.push(pair);
        boundaries += 1;
    }
    assert_eq!(
        post_pairs, POST_COLS_MEASURED_BY_P142A,
        "the life after the SECOND death no longer reads like the life after the first"
    );
    assert_eq!(boundaries, TOTAL_BOUNDARIES, "the corpus changed size");

    // Teeth for the two claims that a no-op could otherwise satisfy.
    // ① the derivation still discriminates between the four ports this ride uses.
    assert_eq!(
        [
            count_of(0.0),
            count_of(0.10),
            count_of(0.60),
            count_of(0.80)
        ],
        [0, 25, 150, 200],
        "the reading model stopped discriminating between port positions"
    );
    // ② the second life was really steered: its death is armed, which a parked paddle never
    //    reaches (P145a: ±1 from the resting byte does not even arm the gate).
    assert_eq!(
        DEATH_BOARD_SECOND.0, 1,
        "the second life died unarmed, so nothing was being steered"
    );
}

/// 【P149a】the fire button joins the whole-frame differential, and the player's own shells
/// change when the gun dies.
///
/// [`a_second_death_and_the_third_life_also_run_on_derived_counts`] is the widest ride in the
/// repo and it never touched `$C061`/`$C062`: every ride in the ledger kept the buttons at
/// rest, so the fire axis had only ever been witnessed at routine level
/// ([`crate::domain_button_tests`]) and the P126a–P133a debt — the wave has to be *produced*
/// by the player — had never moved.
///
/// Here the same steering plan, the same derived counts and the same fused layer carry a
/// press every four frames from frame 20, and the ride runs until the board dies. **1,201
/// boundaries, `diff_fields` empty on all of them, page byte-identical on all of them** — with
/// the button live, which is the point: the press enters through `GunInput::paddle_buttons`
/// exactly like the machine's `LDA $C061,X`, and everything it causes is the board's.
///
/// What the board says, pinned below: the press cadence walks the debounce counter
/// `$42D8` over `10, 11, 12, 0` because `check_button_step` is polled up to three times a
/// frame (`$4135`/`$427D`/`$415C`) and a live counter burns one tick per call — so the fourth
/// press is **never seen** and wakes no record even though four records are free; each press
/// that is seen wakes the first free record of the eight, in order; and the shells then do the
/// game's work — frame 91 is a flier the player shot down (census 3→2, 12 fragments, sound
/// effect 8, score `0 → 5`, the `ShellTailKind::Flier` delta), frame 92 pays the shot's own
/// point (`$5E7B JSR $5BE6`: `5 → 4`).
///
/// The consequence is the headline: this seed with these buttons at rest dies at frame 720
/// (the control ride below re-measures P142a's pinned frame, on the same five death bytes);
/// with the presses live the same plan dies at frame 1,200 on a **byte-identical death scene**.
///
/// What this does **not** prove: the press pattern is authored, not derived — there is still
/// no player model, so the wave's *timing* is the test's even though everything downstream is
/// the board's; one seed, one port plan; the residual has not shrunk; the keyboard axis
/// (`$C000`) is still at rest, and a shot's cost being visible only once the score is above
/// zero is pinned here only for the one frame where it is.
#[test]
fn firing_the_button_buys_the_gun_four_hundred_and_eighty_more_frames() {
    /// The five bytes a death leaves behind: `$42DF`, `$42E1`, `$42EA`, `$42DE`, `$42DB`,
    /// with the frame it was read on.
    type Death = (u32, (u8, u8, u8, u8, [u8; 2]));

    /// Released until the gate is armed (frame 4), then a one-frame press every four frames.
    const FIRST_PRESS_FRAME: u32 = 20;
    const PRESS_EVERY: u32 = 4;
    /// `$42D8` at the frame boundary for the first four presses: `12` minus the polls the
    /// frame has left after the reload — and `0` for the press that finds three ticks still
    /// burning, which all three polls spend decrementing.
    const PRESS_COUNTERS: [u8; 4] = [10, 11, 12, 0];
    /// The eight shell records across those frames and the press after them: one record per
    /// press that was seen, the first free slot each time, and nothing at all on the frame
    /// whose press was swallowed.
    const SHELL_VECTORS: [(u32, [u8; 8]); 5] = [
        (20, [1, 0, 0, 0, 0, 0, 0, 0]),
        (24, [1, 1, 0, 0, 0, 0, 0, 0]),
        (28, [1, 1, 1, 0, 0, 0, 0, 0]),
        (32, [1, 1, 1, 0, 0, 0, 0, 0]),
        (36, [1, 1, 1, 1, 0, 0, 0, 0]),
    ];
    /// The first flier the player's own shell brings down.
    const FIRST_KILL_FRAME: u32 = 91;
    const FLIER_TAIL_SCORE: u16 = 5;
    const FLIER_TAIL_FRAGS: usize = 12;
    const FLIER_CENSUS_AT_KILL: (usize, usize) = (3, 2);
    const FLIER_TAIL_SOUND: [u8; 2] = [8, 1];
    /// `fire_shell`'s own `$5E7B JSR $5BE6 reduce_score`: a shot costs one BCD unit.
    const SHOT_COST_FRAME: u32 = 92;
    const SCORE_AFTER_SHOT: u16 = 4;
    /// P142a's `DEATH_FRAME_FIRST` / P148a's `DEATH_BOARD_FIRST`, re-measured as the control.
    const DEATH_FRAME_SILENT: u32 = 720;
    /// Both deaths leave these five bytes (`$42DF`, `$42E1`, `$42EA`, `$42DE`, `$42DB`).
    const DEATH_BOARD: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    /// The same plan with the presses live: the same death scene, 480 frames later.
    const DEATH_FRAME_FIRING: u32 = 1_200;
    const TOTAL_BOUNDARIES: usize = 1_201;

    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };
    let pressed_at = |frame: u32| frame >= FIRST_PRESS_FRAME && frame.is_multiple_of(PRESS_EVERY);

    // ── the control: the same plan, the buttons at rest ──────────────────────────────
    let silent = {
        let mut m = booted_machine(0);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, steer_zigzag_port(0));
        m.key_down(STEER_KEY);
        assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());
        let mut frame = 0u32;
        loop {
            m.button_down(0, false);
            m.button_down(1, false);
            let pc = ride_life_frame_fused(&mut m, steer_zigzag_port(frame));
            if pc == KEYLOOP {
                let b = m.domain_snapshot();
                break (
                    frame,
                    (
                        b.paddle_sel_flag,
                        b.desired_gun_angle,
                        b.current_gun_angle,
                        b.paddle_num,
                        b.paddle_prev,
                    ),
                );
            }
            frame += 1;
            assert!(
                frame < 6_000,
                "the button-at-rest ride stopped dying at all"
            );
        }
    };
    assert_eq!(
        silent.0, DEATH_FRAME_SILENT,
        "the control ride no longer dies where P142a pinned the first death"
    );
    assert_eq!(
        silent.1, DEATH_BOARD,
        "the control ride's death scene is no longer the byte pattern P148a pinned"
    );

    // ── the ride: the same plan with the fire button live ────────────────────────────
    let mut m = booted_machine(0);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());

    let mut game = Option::<Game>::None;
    let mut boundaries = 0usize;
    let mut death: Option<Death> = None;
    let mut counters: Vec<u8> = Vec::new();
    let mut vectors: Vec<(u32, [u8; 8])> = Vec::new();
    let mut kill = Option::<(u16, u16, usize, usize, usize, [u8; 2])>::None;
    let mut score_after_shot = Option::<u16>::None;
    let mut prev_fliers = 0usize;
    let mut prev_score = 0u16;

    let mut frame = 0u32;
    while frame < 6_000 {
        let pressed = pressed_at(frame);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let port = steer_zigzag_port(frame);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(port_for(num_before, port));
        let pc = ride_life_frame_fused(&mut m, port);
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            paddle_buttons: [pressed, pressed],
            ..quiet_input()
        };
        let game = game.get_or_insert_with(|| {
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        boundaries += 1;
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the death frame carried something besides the latch"
            );
            death = Some((
                frame,
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev,
                ),
            ));
            break;
        }
        assert!(
            diffs.is_empty(),
            "frame {frame}: a press steered the board differently: {diffs:?}",
        );

        if pressed && counters.len() < PRESS_COUNTERS.len() {
            counters.push(board.button_fire_counter);
        }
        if SHELL_VECTORS.iter().any(|(f, _)| *f == frame) {
            vectors.push((
                frame,
                board
                    .shells
                    .iter()
                    .map(|s| s.active)
                    .collect::<Vec<u8>>()
                    .try_into()
                    .expect("eight shell records"),
            ));
        }
        let fliers = board.fliers.iter().filter(|f| f.is_active()).count();
        let score = board.score.value();
        if frame == FIRST_KILL_FRAME {
            kill = Some((
                prev_score,
                score,
                prev_fliers,
                fliers,
                board.shrapnel.iter().filter(|s| s.is_active()).count(),
                board.sound_pair,
            ));
        }
        if frame == SHOT_COST_FRAME {
            score_after_shot = Some(score);
        }
        prev_fliers = fliers;
        prev_score = score;
        frame += 1;
    }
    let (death_frame, death_board) = death.expect("the firing ride never died");

    assert_eq!(
        counters, PRESS_COUNTERS,
        "the debounce no longer burns the machine's three polls per frame"
    );
    assert_eq!(
        vectors, SHELL_VECTORS,
        "the shell find loop no longer wakes the first free record per press"
    );
    let (score_before, score_at_kill, fliers_before, fliers_after, frags, sound) =
        kill.expect("the kill frame was never reached");
    assert_eq!(
        (fliers_before, fliers_after),
        FLIER_CENSUS_AT_KILL,
        "frame {FIRST_KILL_FRAME} is no longer a flier leaving the census"
    );
    assert_eq!(
        (score_before, score_at_kill),
        (0, FLIER_TAIL_SCORE),
        "the kill no longer pays the flier tail's own BCD delta"
    );
    assert_eq!(
        frags, FLIER_TAIL_FRAGS,
        "the kill no longer spawns its own twelve fragments"
    );
    assert_eq!(sound, FLIER_TAIL_SOUND, "the kill's sound effect moved");
    assert_eq!(
        score_after_shot,
        Some(SCORE_AFTER_SHOT),
        "the next press no longer pays the shot's own point"
    );
    assert_eq!(
        death_frame, DEATH_FRAME_FIRING,
        "the presses no longer buy the gun 480 frames"
    );
    assert_eq!(
        death_board, DEATH_BOARD,
        "the firing ride's death scene is no longer identical to the silent one"
    );
    assert_eq!(boundaries, TOTAL_BOUNDARIES, "the corpus changed size");
}

/// What the player is allowed to know at a frame boundary: the gun answers to the paddle
/// (`$42DF` has been written at least once) and how many of the player's own shells are
/// still in the air. Both come out of the domain's own snapshot — neither is a frame
/// number, and neither is read off the CPU.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TriggerView {
    pub(crate) gun_under_paddle_control: bool,
    pub(crate) shells_in_flight: usize,
}

/// What `$42E8` reads at the boundary on which the gun-timer tail saw the `$FF` edge: the tail
/// reloads `$64` and its own DEC leaves `$63`, so this byte names the arming frame (P151a).
/// A second `$63` later in the same life means something armed the timer again.
const TIMER_AFTER_EXPLODE_EDGE: u8 = 0x63;

/// The five bytes a death leaves behind: `$42DF`, `$42E1`, `$42EA`, `$42DE`, `$42DB`.
type Death = (u32, (u8, u8, u8, u8, [u8; 2]));

/// Everything one derived-cadence ride is judged on.
struct Ride {
    boundaries: usize,
    /// The frames the rule asked for a shot.
    presses: Vec<u32>,
    /// The frames a shell record actually woke — the board's answer to those presses.
    shots: Vec<u32>,
    max_census: usize,
    /// 【P153a】How far the frame head's own wave machinery got: `$42E3:$42E2` packed,
    /// `$42EF` the wave counter, `$42DA` the bomber phase, `$42DB` the drop budget, and the
    /// largest live bomb census the ride ever showed.
    max_mode_counter: u16,
    max_wave: u8,
    max_bomber_mode: u8,
    min_drop_budget: u8,
    max_bombs: usize,
    /// 【P153a】The first boundary that saw `$42DA` nonzero, and the first that saw a live
    /// bomb — both produced by the frame head's own wave flip, never by `park_bomber_phase`.
    first_bomber_phase: Option<u32>,
    first_bomb: Option<u32>,
    /// 【P155a】The column the first live bomb arrived in. 【P153a】/【P154a】 quoted the
    /// *frame* a bomb appeared on and never its position; this is the paired half — the frame
    /// belongs to the frame head's counters, the column belongs to the power-on RNG word.
    /// `None` until the ride sees a live bomb.
    first_bomb_column: Option<u8>,
    /// 【P154a】Live bomb records that stopped being live while the row they were last seen at
    /// was **above** [`BOMB_CONTACT_FLOOR`]. Up there the detonation tail cannot read the
    /// record at all (its first gate returns on `y < BOMB_CONTACT_FLOOR`), so this is the
    /// count the bomb-shooting law is judged on: `(frame, last row seen)`. ★The row is the one
    /// the **previous** boundary showed — the row the hand could have aimed at, not a row
    /// measured inside the frame body.
    bombs_shot_down: Vec<(u32, u8, u16)>,
    /// 【P154a】Live bomb records that stopped being live at or below [`BOMB_CONTACT_FLOOR`],
    /// i.e. wherever the detonation tail is allowed to read them. ★Attribution stays open: a
    /// row past the floor makes the tail **able** to retire the record, it does not prove the
    /// tail did.
    bombs_detonated: Vec<(u32, u8)>,
    /// 【P154a】The first boundary that read the drop budget at 0. 【P129a】named the gate this
    /// byte opens — `$42DA` nonzero **and** the wave's budget spent — and never saw it close;
    /// 【P131a】read 33,869 boundaries with this byte never at 0; 【P132a】only reached 0 by
    /// handing the domain an empty budget. ★`255` until the ride sees one.
    first_budget_zero: Option<u32>,
    /// 【P154a】Every boundary on which `$42E0` went up: `(frame, the byte it rose to)`. The
    /// only writer of a higher difficulty is the late entry at `$40DD`, which the frame head
    /// reaches only through the budget gate — so one entry here is one boundary where that
    /// whole chain ran on its own.
    difficulty_steps: Vec<Lift>,
    /// 【P153a】`$42EF` and `$42DB` read **on** the boundary that first saw the bomber phase:
    /// the wave flip's own two writes, caught before anything downstream spends them.
    wave_at_phase: Option<u8>,
    drop_budget_at_phase: Option<u8>,
    /// Every frame the score went up: `(frame, before, after)`.
    gains: Vec<(u32, u16, u16)>,
    /// 【P152a】Frames on which a live paratrooper stopped being live **and** the score rose
    /// the same frame: the shell's own body-kill tail pays 2, a landing pays nothing, so the
    /// pair separates "the player shot it" from "it reached the ground and became a walker".
    para_kills: Vec<u32>,
    /// 【P152a】The same attribution for the aircraft (the flier tail pays 5).
    flier_kills: Vec<u32>,
    max_score: u16,
    max_difficulty: u8,
    /// The boundary that armed the gun-destroy timer, if the ride reached one.
    boom: Option<Boom>,
    /// 【P153a】Every boundary the explode edge reloaded the gun-destroy timer on (the byte
    /// reads `$63` on those frames), oldest first. One entry when the countdown runs to its
    /// end; more than one means something **re-armed** it mid-countdown.
    arms: Vec<Boom>,
    death: Death,
}

/// 【P154a】Everything the boundary that lifted `$42E0` shows, so a difficulty step reads as
/// the whole `$40BF → $40C9 → $40DD` chain instead of as one byte changing. 【P132a】saw that
/// chain on a board it had **handed** an empty budget and measured what the late entry leaves
/// on the same boundary: the bomber phase back at 0 and both drop thresholds reloaded from
/// their tables at the *new* difficulty. A ride that earns the step by staying alive can be
/// compared against that shape entry for entry.
#[derive(Clone, Copy, Debug)]
struct Lift {
    frame: u32,
    /// `$42E0` after the late entry wrote it.
    difficulty: u8,
    /// `$42DA` on the same boundary — the wave the reset cleared.
    bomber_mode: u8,
    /// `$42EF` on the same boundary.
    wave: u8,
    para_threshold: u8,
    flier_threshold: u8,
}

/// Everything visible about the boundary on which `explode_gun` ran.
#[derive(Clone, Copy, Debug)]
struct Boom {
    frame: u32,
    /// The `$41E8` byte *after* the explode edge reloaded it and the tail DEC'd it.
    timer: u8,
    /// Live shrapnel on the frame before / on this frame.
    frags_before: usize,
    frags_at: usize,
    /// The columns the fresh fragments sit in.
    first_column: u8,
    last_column: u8,
    /// `$5B28` and `$5B29` (the walking saboteur's side and column).
    side: u8,
    walker_column: u8,
    fliers: usize,
    paras: usize,
    bombs: usize,
}

/// 【P152a】What the hand on the paddle is allowed to read at a frame boundary: the frame
/// counter (the older rides' authored zig-zag plan needs it) plus **the domain's own reading**
/// of that boundary. No CPU register, no page byte, no memory read.
///
/// 【P162b】the three entity lists became [`Sighting`](sabotage_domain::Sighting). The
/// projection used to be spelled out here — twice, straight from the snapshot's records — and
/// the aiming laws then had to be handed a re-encoded copy of it, which meant the harness could
/// disagree with the domain about what a boundary shows and the rides would still go green. Now
/// there is one projection in the repo,
/// [`boundary_sighting`](sabotage_domain::DomainSnapshot::boundary_sighting), and a ride cannot
/// drift away from it.
pub(crate) struct HandView {
    pub(crate) frame: u32,
    /// The angle the boundary left on the barrel (`$42EA`) and what was falling: the paras that
    /// have actually left the aircraft — open chute or free fall; the negative countdown slots
    /// are still inside the plane and cannot be shot at — each carrying its own row change, so a
    /// law never has to know a fall speed; every live aircraft; and every live bomb.
    /// 【P154a】A bomb's column is the record's `x_hi`, which the drop gate at `$696F` fills
    /// straight from the dropping aircraft's column, so bombs and aircraft share the one column
    /// space. The row is what decides whether a bomb is still in reach: the detonation tail only
    /// lets a record retire itself at [`BOMB_CONTACT_FLOOR`](sabotage_domain::BOMB_CONTACT_FLOOR)
    /// (touching something already drawn) or at [`BOMB_GUN_FLOOR`](sabotage_domain::BOMB_GUN_FLOOR),
    /// and either way the third of its three writes arms the gun-destroy timer. ★That test reads
    /// the **row** and the `$81` flag only — no column, no distance from the gun — so on the
    /// evidence available a hand cannot dodge a bomb, it can only try to reach one before it
    /// reaches the floor.
    pub(crate) sight: sabotage_domain::Sighting,
}

/// 【P162b】The angle the hand starts from: the boot leaves `$42EA` at the bottom of the aimable
/// range and the first boundary has not let the paddle move it, so this is not a measurement —
/// it is [`GUN_ANGLE_MIN`](sabotage_domain::GUN_ANGLE_MIN) by another name.
const GUN_ANGLE_AT_FIRST_BOUNDARY: u8 = sabotage_domain::GUN_ANGLE_MIN;

/// What the hand decided for the next frame: where port 1 goes, and — for an aiming law —
/// which angle it was reaching for, so the ride can tell the ask apart from the result.
pub(crate) struct Command {
    pub(crate) port: f64,
    pub(crate) aimed: Option<u8>,
}

#[derive(Debug)]
/// What an aiming law itself did, kept apart from [`Ride`] so a hand change cannot quietly
/// rewrite the trigger numbers P150a pinned.
struct HandNotes {
    /// Boundaries where the law named an angle at all.
    aimed: usize,
    /// Boundaries where the barrel had actually reached the angle the law asked for one
    /// boundary earlier.
    on_target: usize,
    /// The widest gap between an asked-for angle and the barrel, in angle units.
    worst_error: u8,
    /// The first boundary whose frame the law asked for an angle on.
    first_aim: Option<u32>,
    /// The boundaries where the law had nothing to aim at and held instead.
    held: usize,
}

/// 【P161b】The muzzle a shell wakes on for a gun angle: the domain's
/// [`muzzle_at`](sabotage_domain::muzzle_at), read back as the pixel/row pair this file's laws
/// were written against. The tables it walks
/// ([`SHELL_MUZZLE_ANGLE_TABLE`](sabotage_domain::SHELL_MUZZLE_ANGLE_TABLE) into
/// [`SHELL_MUZZLE_X_TABLE`](sabotage_domain::SHELL_MUZZLE_X_TABLE)/
/// [`SHELL_MUZZLE_Y_TABLE`](sabotage_domain::SHELL_MUZZLE_Y_TABLE)) are the domain's own, so
/// this is an adapter and not a second copy. 【P152a】wrote the copy; the four direction
/// readings pinned in `the_aiming_law_reads_the_fan_not_the_trigonometer` below are what says
/// the adapter answers the same questions: the pair for angle 28 is `(127, 156)`, and angle 0
/// has no muzzle because that is where `explode_gun` parks a destroyed gun.
fn muzzle_at(angle: u8) -> Option<(u16, u16)> {
    let point = sabotage_domain::muzzle_at(angle)?;
    Some((point.pixel, point.row))
}

/// 【P161b】One gun angle's flight vector in **screen** coordinates (x right, y down): the
/// domain's [`flight_vector`](sabotage_domain::flight_vector) with its 8.8 pairs turned back
/// into the two integers the witnesses below compare. [`update_shells`](sabotage_domain::update_shells)
/// adds the table's `dx` and subtracts its `dy`, so the table's `dy` is screen-**up** and the
/// whole `4..=52` sweep flies upward; the angle only chooses how far sideways it goes.
fn flight_vector(angle: u8) -> (i16, i16) {
    let vector = sabotage_domain::flight_vector(angle)
        .expect("every angle this file iterates is inside the aimable range");
    (vector.dx.as_i16(), vector.screen_dy())
}

/// 【P161b】The pixel an aim at a target standing in `column` should pass through: the
/// domain's [`column_centre_pixel`](sabotage_domain::column_centre_pixel).
/// [`x_pixel_to_column`](sabotage_domain::x_pixel_to_column) is `pixel / 7 + 1`, so column `c`
/// owns pixels `7(c-1) ..= 7(c-1)+6` and the middle of that window is the honest ask.
fn column_centre_pixel(column: u8) -> u16 {
    sabotage_domain::column_centre_pixel(column)
}

/// A pixel/row pair as the domain's policy sees it.
fn playfield(point: (u16, u16)) -> sabotage_domain::ScreenPoint {
    sabotage_domain::ScreenPoint {
        pixel: point.0,
        row: point.1,
    }
}

/// 【P161b】The angle whose table flight vector points most directly at `target`, seen from the
/// muzzle the barrel already has: the domain's
/// [`angle_aimed_at`](sabotage_domain::angle_aimed_at). No trigonometry and no magic numbers on
/// either side — [`SHELL_DELTA_TABLE`](sabotage_domain::SHELL_DELTA_TABLE) is a **near-circular
/// fan**, every reachable entry within a byte of 256 long, so maximising the dot product *is*
/// maximising the cosine. `None` still means "no direction the gun can fire along", which for a
/// fan that only points upward includes everything straight below the muzzle.
fn angle_aimed_at(muzzle: (u16, u16), target: (u16, u16)) -> Option<u8> {
    sabotage_domain::angle_aimed_at(playfield(muzzle), playfield(target))
}

/// 【P152a】A player model with no frame number in it: point the barrel at the thing that is
/// about to kill you. 【P161b】moved the law itself into
/// [`aim_at_nearest_threat`](sabotage_domain::aim_at_nearest_threat); what stays here is the
/// adapter, because the rides in this file hand a `&HandView` to `run`/`ride_with_laws`.
///
/// 【P151a】settled the death mechanism — the gun dies when a **walking saboteur** reaches its
/// column, and a walker is what a landed paratrooper becomes — so the urgent target is the para
/// with the largest row, the one closest to the ground. With nothing falling there is nothing
/// that can reach the gun, and the law aims at the lowest aircraft instead, which is where the
/// next para comes from.
fn aim_at_the_nearest_threat(view: &HandView) -> Option<u8> {
    sabotage_domain::aim_at_nearest_threat(&view.sight.sight())
}

/// The crosshair, split off the target chooser so two laws can differ in **one** variable.
/// 【P153a】wrote this arithmetic for a paratrooper; 【P154a】reused it byte for byte for a bomb,
/// which is what let a bomb-shooting ride be read as a single-difference experiment against
/// 【P153a】's V2 rather than as a new player model. 【P161b】moved it to
/// [`angle_led_at`](sabotage_domain::angle_led_at); the estimate is still the harness's own (see
/// ([`LEAD_PIXELS_PER_FLIGHT_FRAME`](sabotage_domain::LEAD_PIXELS_PER_FLIGHT_FRAME)]) and the machine still owns the shell.
fn led_angle(muzzle: (u16, u16), column: u8, row: u8, drow: i8) -> Option<u8> {
    sabotage_domain::angle_led_at(
        playfield(muzzle),
        sabotage_domain::SightedObject::new(column, row, drow),
    )
}

/// 【P153a】Same target as [`aim_at_the_nearest_threat`], different **crosshair**: aim where the
/// target will be when the shell gets there, not where it is. Two readings do the work, both
/// already in the record the law is allowed to read —
/// * the row **change** (`old_y` is the record's own previous-row mirror, so the law never
///   hard-codes a fall speed), and
/// * the muzzle-to-target distance, turned into flight frames by
///   [`LEAD_PIXELS_PER_FLIGHT_FRAME`](sabotage_domain::LEAD_PIXELS_PER_FLIGHT_FRAME).
///
/// The clamp keeps the estimate inside one shell's life, and the row stays on the playfield
/// ([`HIRES_ROWS`](sabotage_domain::HIRES_ROWS) minus one). 【P161b】moved the law to
/// [`lead_nearest_threat`](sabotage_domain::lead_nearest_threat).
fn lead_the_nearest_threat(view: &HandView) -> Option<u8> {
    sabotage_domain::lead_nearest_threat(&view.sight.sight())
}

/// 【P154a】【P153a】's crosshair, with the **target order** changed: a falling bomb comes before
/// anything falling slower.
///
/// Why a hand should care at all is a machine reading, not a guess: [`Ride::arms`] of 【P153a】
/// caught the bomb's own detonation tail arming the gun-destroy timer twice, and the tail's gate
/// ([`bomb_detonation_step`](sabotage_domain::bomb_detonation_step)) tests the record's **row**
/// against [`BOMB_CONTACT_FLOOR`](sabotage_domain::BOMB_CONTACT_FLOOR)/[`BOMB_GUN_FLOOR`]
/// (sabotage_domain::BOMB_GUN_FLOOR) plus the `$81` page-contact flag — never a column, never a
/// distance from the gun. So the bomb that reaches the floor is the thing that kills the gun, and
/// the ledger's one open question about it is whether a shell can retire the record first
/// ([`shell_hits_bomb`](sabotage_domain::shell_hits_bomb) exists; the bomb's own `$6B01` hit
/// branch was already measured). This law buys the ride the chance to answer that; whether the
/// answer is worth any frames is the measurement.
///
/// A bomb no fan vector can point at is skipped rather than answered, and so is a second one
/// hiding behind it: the law takes the **lowest reachable** bomb. 【P161b】moved it to
/// [`shoot_bombs_first`](sabotage_domain::shoot_bombs_first), where the walk became a scan that
/// keeps the strictly lower row: same choice as the old stable descending sort, including two
/// bombs at an equal row (the earlier record keeps it), and pinned there by
/// `the_bomb_law_takes_the_lowest_reachable_bomb`. With no bomb in reach it **is**
/// [`lead_the_nearest_threat`].
fn shoot_the_bombs_first(view: &HandView) -> Option<u8> {
    sabotage_domain::shoot_bombs_first(&view.sight.sight())
}

/// 【P155a】the domain's opening frame with the power-on RNG word parked at `rng_seed`, and
/// 【P179a】the steer key arriving as a **press**.
///
/// Not a second opening: 【P94b】's seam, reused — the seed goes onto the state the opening
/// frame **consumes**, never over the state it produced (seeding afterwards breaks the machine
/// and the domain together, because the frame body draws from the word before it steps; the
/// sibling [`domain_opening_tests::domain_opening_seeded`] documents the same hole).
///
/// ★For `rng_seed == 0` this is `Game::opening_from_press_by_hand` verbatim, and that is measured
/// rather than assumed: the word [`Game::attract`] carries is the one the boot leaves at `$42E4`,
/// so the seed-0 branch hands on the same snapshot. Every number 【P147a】–【P154a】 quoted comes
/// out of that branch, unchanged.
///
/// Same seed, same word at `$42E4`, same paddle counts, same first frame body as the byte door it
/// replaced — only **who holds the byte** changes: the session arms its own `KeyLatch` with the
/// seven-bit `steer_code`, and [`Game::restart_from_press_by_hand`] reads it at `$4044`'s moment,
/// so the frame body's keyboard half is no longer handed in from outside. ★Every number the rides
/// built on this seam quote (【P147a】 onward) came out unchanged, which is what makes the swap a
/// transcription and not a re-tune. ★【P183a】retired the byte-gate twin this doc used to name:
/// every seeded opening in this file now comes through this door, so nothing here can reach a
/// `RestartInput` any more.
fn opening_from_press_seeded(
    rng_seed: u16,
    high_score: Bcd16,
    steer_code: u8,
    paddle_counts: [u8; 2],
    paddle_count: u8,
    paddle_buttons: [bool; 2],
) -> Game {
    let attract = Game::attract(high_score);
    assert_eq!(
        attract.snapshot().rng_state,
        0,
        "the unseeded opening no longer carries the power-on word the boot leaves at $42E4, so
         seed 0 stops being this ride's zeroth case and every number above it needs re-quoting"
    );
    let mut game = if rng_seed == 0 {
        attract
    } else {
        let (mut snapshot, page) = attract.into_parts();
        snapshot.rng_state = rng_seed;
        Game::new(snapshot, page)
    };
    game.press_key(steer_code);
    assert_eq!(
        game.restart_from_press_by_hand(paddle_counts, paddle_count, paddle_buttons),
        RestartOutcome::Restarted,
        "a seeded opening still needs the key the loop accepts"
    );
    game
}

/// 【P147a】's fused ride with **both** player laws handed in: `hand` chooses the port for
/// frame `f` and `rule` chooses whether frame `f` presses, each decided from the boundary at
/// `f - 1` the way a player reads the screen, and each decision reaches the board through
/// `LDA $C061,X` / `LDA $C061,X`-adjacent `LDA $C062` and the domain through
/// [`sabotage_domain::machine_shape::GunInput`] on the same frame. Counts stay derived from the port
/// position, the port choice from the **domain's** `paddle_num`, the fused layer stays on,
/// and the ride ends at the first `KEYLOOP`. Every boundary still carries the full
/// `diff_fields` plus the 8,192-byte page.
fn ride_with_laws_seeded(
    rng_seed: u16,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> (Ride, HandNotes) {
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };

    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());

    let mut game = Option::<Game>::None;
    let mut out = Ride {
        boundaries: 0,
        presses: Vec::new(),
        shots: Vec::new(),
        max_census: 0,
        max_mode_counter: 0,
        max_wave: 0,
        max_bomber_mode: 0,
        min_drop_budget: 255,
        max_bombs: 0,
        first_bomber_phase: None,
        first_bomb: None,
        first_bomb_column: None,
        bombs_shot_down: Vec::new(),
        bombs_detonated: Vec::new(),
        first_budget_zero: None,
        difficulty_steps: Vec::new(),
        wave_at_phase: None,
        drop_budget_at_phase: None,
        gains: Vec::new(),
        para_kills: Vec::new(),
        flier_kills: Vec::new(),
        max_score: 0,
        max_difficulty: 0,
        boom: None,
        arms: Vec::new(),
        death: (0, (0, 0, 0, 0, [0, 0])),
    };
    let mut notes = HandNotes {
        aimed: 0,
        on_target: 0,
        worst_error: 0,
        first_aim: None,
        held: 0,
    };
    // At the first boundary the player has seen nothing yet, so the first frame is not
    // pressed: the rule's own first press is a measurement, not a constant.
    let mut view = TriggerView {
        gun_under_paddle_control: false,
        shells_in_flight: 0,
    };
    let mut hand_view = HandView {
        frame: 0,
        sight: sabotage_domain::Sighting::new(GUN_ANGLE_AT_FIRST_BOUNDARY),
    };
    let mut asked: Option<u8> = None;
    // ★【P179a】How many times the two latches were held against each other. The driver pins it at
    // `2 * boundaries - 1` — before and after every frame body except the opening frame's
    // "before", which has no session to ask — so "at every boundary" stays a number.
    let mut latch_checks = 0usize;
    // 【P154a】Per-slot memory of which bomb records were live and the row each was last seen
    // at, so a retirement can be split by the row the tail is or is not allowed to read.
    let mut bombs_before: Vec<(bool, u8)> = Vec::new();
    let mut last_difficulty = 0u8;
    let mut prev_score = 0u16;
    let mut frags_before = 0usize;
    let mut paras_before = 0usize;
    let mut fliers_before = 0usize;
    let mut frame = 0u32;
    loop {
        let pressed = rule(view);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let command = hand(&hand_view);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(port_for(num_before, command.port));
        // ★【P179a】Before anything runs, each side is asked what its **own** `$C000` answers.
        // Nothing hands the domain a keyboard byte any more; frame 0 has no session yet (the
        // opening press *is* the construction), so its comparison runs after the frame.
        let offered = if let Some(g) = game.as_ref() {
            let domain_byte = g.keyboard_reading();
            let board_byte = m.key_latch_byte();
            assert_eq!(
                domain_byte, board_byte,
                "frame {frame}: the domain's latch reads {domain_byte:#04x} where the board's \
                 reads {board_byte:#04x}"
            );
            latch_checks += 1;
            Some(domain_byte)
        } else {
            None
        };
        let pc = ride_life_frame_fused(&mut m, command.port);
        let game = game.get_or_insert_with(|| {
            opening_from_press_seeded(
                rng_seed,
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                count,
                [pressed, pressed],
            )
        });
        if let Some(offered) = offered {
            // The frame body runs on the byte this session's own latch reported a moment ago.
            let ran = game.tick(count, [pressed, pressed]);
            assert_eq!(
                ran.keyboard, offered,
                "frame {frame}: the frame did not run on the latch the domain reported"
            );
        }
        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "frame {frame}: after the frame body the two latches disagree — one side spent a \
             strobe the other kept"
        );
        latch_checks += 1;
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        out.boundaries += 1;
        if pressed {
            out.presses.push(frame);
        }
        // The hand is judged a boundary later, against the barrel the board settled on.
        if let Some(wanted) = asked {
            let got = board.current_gun_angle;
            if wanted == got {
                notes.on_target += 1;
            }
            notes.worst_error = notes.worst_error.max(wanted.abs_diff(got));
        }
        if command.aimed.is_some() {
            notes.aimed += 1;
            if notes.first_aim.is_none() {
                notes.first_aim = Some(frame);
            }
        } else {
            notes.held += 1;
        }
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the death frame carried something besides the latch"
            );
            out.death = (
                frame,
                (
                    board.paddle_sel_flag,
                    board.desired_gun_angle,
                    board.current_gun_angle,
                    board.paddle_num,
                    board.paddle_prev,
                ),
            );
            break;
        }
        assert!(
            diffs.is_empty(),
            "frame {frame}: the rule steered the board differently: {diffs:?}",
        );
        let armed = board.exploding_gun_counter == TIMER_AFTER_EXPLODE_EDGE;
        if (board.exploding_gun_counter != 0 && out.boom.is_none()) || armed {
            let frags: Vec<u8> = board
                .shrapnel
                .iter()
                .filter(|s| s.is_active())
                .map(|s| s.x_column)
                .collect();
            let event = Boom {
                frame,
                timer: board.exploding_gun_counter,
                frags_before,
                frags_at: frags.len(),
                first_column: frags.iter().min().copied().unwrap_or(0),
                last_column: frags.iter().max().copied().unwrap_or(0),
                side: board.sabotage_side,
                walker_column: board.saboteur.walk_x_hi,
                fliers: board.fliers.iter().filter(|f| f.is_active()).count(),
                paras: board.paras.iter().filter(|p| p.is_active()).count(),
                bombs: board.bombs.iter().filter(|b| b.is_active()).count(),
            };
            if armed {
                out.arms.push(event);
            }
            if out.boom.is_none() {
                out.boom = Some(event);
            }
        }
        frags_before = board.shrapnel.iter().filter(|s| s.is_active()).count();
        let paras_now = board.paras.iter().filter(|p| p.is_active()).count();
        let fliers_now = board.fliers.iter().filter(|f| f.is_active()).count();
        let scored = board.score.value() > prev_score;
        if scored {
            if paras_now < paras_before {
                out.para_kills.push(frame);
            }
            if fliers_now < fliers_before {
                out.flier_kills.push(frame);
            }
        }
        paras_before = paras_now;
        fliers_before = fliers_now;
        let census = board.shells.iter().filter(|s| s.active != 0).count();
        if census > view.shells_in_flight {
            out.shots.push(frame);
        }
        out.max_census = out.max_census.max(census);
        out.max_mode_counter = out.max_mode_counter.max(board.heli_mode_counter);
        out.max_wave = out.max_wave.max(board.wave_counter);
        out.max_bomber_mode = out.max_bomber_mode.max(board.bomber_mode);
        out.min_drop_budget = out.min_drop_budget.min(board.bomb_drop_counter);
        if board.bomb_drop_counter == 0 && out.first_budget_zero.is_none() {
            out.first_budget_zero = Some(frame);
        }
        if board.difficulty > last_difficulty {
            out.difficulty_steps.push(Lift {
                frame,
                difficulty: board.difficulty,
                bomber_mode: board.bomber_mode,
                wave: board.wave_counter,
                para_threshold: board.para_drop_threshold,
                flier_threshold: board.flier_create_threshold,
            });
        }
        last_difficulty = board.difficulty;
        let bombs_live: Vec<(bool, u8)> =
            board.bombs.iter().map(|b| (b.is_active(), b.y)).collect();
        let bombs_now = bombs_live.iter().filter(|(live, _)| *live).count();
        if bombs_before.len() == bombs_live.len() {
            for slot in 0..BOMB_SLOTS {
                let (was_live, last_row) = bombs_before[slot];
                let (is_live, _) = bombs_live[slot];
                if was_live && !is_live {
                    if last_row >= BOMB_CONTACT_FLOOR {
                        out.bombs_detonated.push((frame, last_row));
                    } else {
                        out.bombs_shot_down.push((
                            frame,
                            last_row,
                            board.score.value().saturating_sub(prev_score),
                        ));
                    }
                }
            }
        }
        bombs_before = bombs_live;
        out.max_bombs = out.max_bombs.max(bombs_now);
        if board.bomber_mode != 0 && out.first_bomber_phase.is_none() {
            out.first_bomber_phase = Some(frame);
            out.wave_at_phase = Some(board.wave_counter);
            out.drop_budget_at_phase = Some(board.bomb_drop_counter);
        }
        if bombs_now != 0 && out.first_bomb.is_none() {
            out.first_bomb = Some(frame);
            out.first_bomb_column = board.bombs.iter().find(|b| b.is_active()).map(|b| b.x_hi);
        }
        let score = board.score.value();
        if score > prev_score {
            out.gains.push((frame, prev_score, score));
        }
        out.max_score = out.max_score.max(score);
        out.max_difficulty = out.max_difficulty.max(board.difficulty);
        prev_score = score;
        view = TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: census,
        };
        hand_view = HandView {
            frame: frame + 1,
            sight: board.boundary_sighting(),
        };
        asked = command.aimed;
        frame += 1;
        assert!(frame < 20_000, "the derived ride stopped dying at all");
    }
    assert_eq!(
        latch_checks,
        2 * out.boundaries - 1,
        "this ride stopped comparing the two latches on both sides of every boundary it crossed"
    );
    (out, notes)
}

/// 【P155a】[`ride_with_laws_seeded`] at the word the emulator's boot leaves at `$42E4`
/// (`$0000`). ★Every number the ledger quotes — 【P147a】's 2,046 boundaries through
/// 【P154a】's 5,283 — comes from this call, and the batch that opened the seed axis changed no
/// constant in this file, so the unchanged seed-0 rides doubling as the regression guard is
/// the point of keeping the wrapper.
fn ride_with_laws(
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> (Ride, HandNotes) {
    ride_with_laws_seeded(0, hand, rule)
}

/// 【P147a】's fused ride with the trigger handed to `rule`: the press for frame `f` is
/// decided from the boundary at `f - 1`, the way a player reads the screen, and that one
/// decision reaches the board through `LDA $C061,X` and the domain through
/// [`sabotage_domain::machine_shape::GunInput::paddle_buttons`] on the same frame. Counts stay derived
/// from the port position, the port from the **domain's** `paddle_num`, the fused layer
/// stays on, and the ride ends at the first `KEYLOOP`.
///
/// 【P152a】The hand is [`steer_zigzag_port`], i.e. the authored four-notch plan P142a
/// wrote: this wrapper is what makes the aimed ride a **single-difference** experiment
/// against P150a/P151a, whose numbers all come from here.
fn ride_with_trigger_rule(rule: impl Fn(TriggerView) -> bool) -> Ride {
    ride_with_laws(
        |view| Command {
            port: steer_zigzag_port(view.frame),
            aimed: None,
        },
        rule,
    )
    .0
}

/// 【P150a】the trigger comes from a rule over the model, not from the frame counter.
///
/// 【P149a】 put `$C061`/`$C062` into the whole-frame differential, but its presses were
/// `frame % 4 == 0`: the *timing* of the wave was still authored by the test, which is exactly
/// the half of the P126a–P133a debt that batch admitted it had left. Here the press is a rule
/// over the domain's own boundary state — whether the gun answers to the paddle
/// ([`DomainSnapshot::paddle_sel_flag`]) and how many of the player's own shells are still in
/// the air — and there is no frame number anywhere in the decision. Two such rules bracket the
/// cadence space, and both ride the board to its death with `diff_fields` empty and the page
/// byte-identical on every boundary.
///
/// Firing **only when the barrel is empty** produces one shot every 21 frames, which is not a
/// number anyone chose: it is the flight time of the shell the rule is waiting for, one record
/// live at a time (max census 1), 29 shots across the life. It kills three fliers (each paying
/// the tail's own 5) and dies at frame **704** — *sixteen frames before* the button-at-rest
/// control P149a re-measured at 720 — on the same five death bytes. Shooting sparingly is not
/// free: the wave the player's own shells produce comes back sooner.
///
/// **Holding the trigger down** from the arming frame presses on every remaining frame (1,336
/// of them) and still only gets **284** shots out of the board, at gaps of 4, 5 or 8 frames and
/// never faster. That floor is `$42D8`'s: twelve ticks burned by at most three polls a frame.
/// So P149a's authored every-fourth-frame cadence was not a choice at all — it is the machine's
/// ceiling — and this denser player dies later (frame **1,340**) on a *different* scene, the
/// gun pinned at its `$34` clamp. 2,046 boundaries across the two rides, the widest corpus in
/// the ledger: the wave's timing is now the player's rule, and everything downstream is the
/// board's.
///
/// What this does **not** prove: the rule lives in the harness, not in the domain — there is
/// still no `PlayerPolicy` for a frontend to run, so a real player model is still missing; the
/// rule sees only two bytes' worth of the screen, not the page; one seed, one port plan; the
/// score still ends at zero on both rides (each shot costs a point and only fliers pay) and
/// `$42E0` never leaves 0, so neither ride reaches a wave transition; the residual has not
/// shrunk (zero rule changes, `PIN_FINAL_STATE` untouched).
#[test]
fn a_rule_over_the_guns_own_state_pulls_the_trigger() {
    /// The first frame either rule can press at: the arming frame. Derived here (the rule has
    /// no frame number), pinned so that a change to the sel latch is witnessed.
    const FIRST_PRESS_FRAME: u32 = 5;
    /// P142a's first death with the buttons at rest, re-pinned by P149a as its control.
    const DEATH_FRAME_AT_REST: u32 = 720;
    /// The death scene P142a/P148a/P149a keep landing on.
    const DEATH_BOARD: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    /// `$42D8`'s floor: 12 ticks over at most three polls a frame ⇒ never a shot faster than
    /// every fourth frame, however hard the trigger is held.
    const MIN_SHOT_GAP: u32 = 4;
    /// The shell flight the empty-barrel rule has to wait out.
    const SHELL_FLIGHT_FRAMES: u32 = 21;
    /// P149a's authored every-fourth-frame death, which the denser derived rule overtakes.
    const DEATH_FRAME_AUTHORED_P149A: u32 = 1_200;
    const DEATH_FRAME_EMPTY_BARREL: u32 = 704;
    const BOUNDARIES_EMPTY_BARREL: usize = 705;
    const SHOTS_EMPTY_BARREL: usize = 29;
    const DEATH_FRAME_HELD: u32 = 1_340;
    const BOUNDARIES_HELD: usize = 1_341;
    const SHOTS_HELD: usize = 284;
    const TOTAL_BOUNDARIES: usize = BOUNDARIES_EMPTY_BARREL + BOUNDARIES_HELD;
    /// Both lives end on zero: `fire_shell`'s own point against what the tails pay.
    const PEAK_SCORE_EMPTY_BARREL: u16 = 11;
    const PEAK_SCORE_HELD: u16 = 9;

    let shot_gaps = |r: &Ride| -> Vec<u32> {
        r.shots
            .windows(2)
            .map(|w| w[1].checked_sub(w[0]).expect("shots in order"))
            .collect()
    };

    // ── rule 1: fire only when the barrel is empty ─────────────────────────────────────
    let empty = ride_with_trigger_rule(|v| v.gun_under_paddle_control && v.shells_in_flight == 0);
    assert_eq!(
        empty.presses.first().copied(),
        Some(FIRST_PRESS_FRAME),
        "the empty-barrel rule no longer starts pressing on the arming frame"
    );
    assert_eq!(
        empty.shots.first().copied(),
        Some(FIRST_PRESS_FRAME),
        "the first press that found an armed gun no longer woke a shell"
    );
    assert_eq!(
        empty.shots.len(),
        SHOTS_EMPTY_BARREL,
        "the empty-barrel rule no longer fired {} shells",
        SHOTS_EMPTY_BARREL
    );
    assert_eq!(
        empty.max_census, 1,
        "a rule that waits for the barrel to empty let more than one shell live"
    );
    let gaps = shot_gaps(&empty);
    assert!(
        gaps.iter().all(|g| (19..=25).contains(g)),
        "the shell flight is no longer ~{SHELL_FLIGHT_FRAMES} frames: {gaps:?}"
    );
    assert_eq!(
        empty.shots[1..8],
        [30, 51, 72, 93, 114, 135, 156],
        "the shot cadence is no longer one shell per flight"
    );
    assert_eq!(
        empty.gains,
        [(175, 0, 5), (215, 3, 8), (255, 6, 11)],
        "the sparse player's kills are no longer three flier tails"
    );
    assert_eq!(
        empty.death.0, DEATH_FRAME_EMPTY_BARREL,
        "the empty-barrel ride no longer dies where the board put it"
    );
    assert_eq!(
        empty.death.1, DEATH_BOARD,
        "the empty-barrel death scene moved off the scene P142a pinned"
    );
    assert!(
        empty.death.0 < DEATH_FRAME_AT_REST,
        "shooting once per flight no longer costs the gun frames: {} vs the {} it survives at rest",
        empty.death.0,
        DEATH_FRAME_AT_REST
    );
    assert_eq!(
        empty.boundaries, BOUNDARIES_EMPTY_BARREL,
        "the empty-barrel corpus changed size"
    );

    // ── rule 2: hold the trigger down once the gun answers to the paddle ───────────────
    let held = ride_with_trigger_rule(|v| v.gun_under_paddle_control);
    assert_eq!(
        held.presses.first().copied(),
        Some(FIRST_PRESS_FRAME),
        "the held trigger no longer starts on the arming frame"
    );
    assert!(
        held.presses.windows(2).all(|w| w[1] == w[0] + 1),
        "a held trigger is no longer pressed on every frame after arming"
    );
    assert_eq!(
        held.presses.len(),
        held.boundaries - FIRST_PRESS_FRAME as usize,
        "the held trigger no longer covers every frame from the arming frame to the death"
    );
    assert_eq!(
        held.shots.len(),
        SHOTS_HELD,
        "the board no longer releases {} shots for a trigger held forever",
        SHOTS_HELD
    );
    let held_gaps = shot_gaps(&held);
    assert!(
        held_gaps.iter().all(|g| (MIN_SHOT_GAP..=8).contains(g)),
        "the debounce floor moved off {MIN_SHOT_GAP} frames: {held_gaps:?}",
    );
    assert_eq!(
        held.max_census, 6,
        "eight shell records no longer saturate at six live shells"
    );
    assert_eq!(
        held.death.0, DEATH_FRAME_HELD,
        "the densest derived cadence no longer dies where the board put it"
    );
    assert_eq!(
        held.death.1,
        (1, 0x34, 0x1b, 1, [0x34, 0x34]),
        "the held-trigger death scene moved off the top clamp"
    );
    assert_ne!(
        held.death.1, DEATH_BOARD,
        "the dense ride now dies on the sparse ride's scene: the cadence stopped mattering"
    );
    assert!(
        held.death.0 > DEATH_FRAME_AUTHORED_P149A,
        "a trigger held forever no longer outlives P149a's authored cadence ({DEATH_FRAME_AUTHORED_P149A})"
    );
    assert_eq!(
        held.boundaries, BOUNDARIES_HELD,
        "the held-trigger corpus changed size"
    );

    // ── what neither rule reached, stated as a fact about the corpus ───────────────────
    assert_eq!(
        empty.max_difficulty, 0,
        "the sparse ride left difficulty 0 for the first time"
    );
    assert_eq!(
        held.max_difficulty, 0,
        "the dense ride left difficulty 0 for the first time"
    );
    // Three flier tails (15) against 29 shots spent peaks the sparse ride at 11; 284 shots
    // against 21 gains peaks the dense one at 9. Both end the life on zero.
    assert_eq!(
        (empty.max_score, held.max_score),
        (PEAK_SCORE_EMPTY_BARREL, PEAK_SCORE_HELD),
        "the shot economy no longer pins both scores near zero"
    );
    assert_eq!(
        empty.boundaries + held.boundaries,
        TOTAL_BOUNDARIES,
        "the corpus changed size"
    );
}

/// 【P151a】the ledger's most-quoted frame number stops being a magic number.
///
/// Every whole-life witness in this module has died on a frame someone pinned: 720
/// (【P142a】, re-measured by 【P147a】/【P149a】), 1,737 (【P148a】), 1,200 (【P149a】), 704 and
/// 1,340 (【P150a】). Nothing in the ledger ever said *why*. This test says why, on the three
/// rides 【P150a】 already runs: each of them dies exactly **99 frames after the frame the
/// gun-destroy timer was armed**, and the arming is not a collision — no flier, no para and no
/// bomb is alive on the frame it happens.
///
/// The mechanism, witnessed at the boundary and matching [`crate`]::`sabo_cycle_reseat`'s
/// `ExplodeGun` exit: the walking saboteur scans the ground towards the gun, and the frame its
/// scan reaches the gun's boundary column (`16` for side 1 — the held-trigger ride is caught
/// standing there — `21` for side 2) writes `$FF` into `$41E8`. The gun-timer tail runs in that
/// same frame: it zeroes the angle, XORs the pedestal once, calls `add_shrapnel` with its own
/// burst (`kind 4`, `col_hi $12`, `col_lo $2` — the fourteen fragments in columns 18-19 that
/// appear with **nothing live the frame before**, which is also what rules out the *other*
/// writer of `$FF`, the bomb hit leg at `$6A6D`, since that one retires a live bomb and would
/// need one on the previous boundary), reloads the timer with `$64`, and DEC's it — so the byte
/// a boundary can observe is `$63`, and 99 more frames of DEC end the frame in `warm_init`.
///
/// Pinned: explode edges at frames 621 (at rest), 1,241 (held trigger) and 605 (empty barrel),
/// each with `$63` in the timer and the same fourteen fragments in the same two columns, and
/// `death == boom + 99` — 720, 1,340, 704 — which is where every one of those numbers the
/// ledger has been carrying comes from.
///
/// What this does **not** prove: that a *live* bomb can be the writer (the ride never gets one:
/// `max_bombs` stays 0 across this corpus); that the arrival column is 21 for side 2 (the two
/// side-1 rides are what the boundary shows, and the silent/empty rides read `$00` in `$5B29`
/// because the exit returns before the walk is re-seeded); that a shell can stop a walker — this
/// is why the rides die, not how a player would prevent it; and the residual is unchanged (zero
/// rule changes, `PIN_FINAL_STATE` untouched).
#[test]
fn the_death_the_rides_keep_landing_on_is_one_saboteur_arrival_plus_ninety_nine_frames() {
    /// `$64` minus the DEC the tail runs right after it: the frames between the explode edge
    /// and the frame that leaves `MAIN` for `warm_init`.
    const GUN_TIMER_FRAMES: u32 = 99;
    /// What `$41E8` reads at the boundary of the explode frame, after the reload and the DEC.
    const GUN_TIMER_AT_BOOM: u8 = 0x63;
    /// `explode_gun`'s own burst (`$6C1B-$6C30`): fourteen records, columns 18 and 19.
    const BURST_FRAGMENTS: usize = 14;
    const BURST_FIRST_COLUMN: u8 = 18;
    const BURST_LAST_COLUMN: u8 = 19;
    /// The gun's boundary column a side-1 walker walks into (`$5993`).
    const GUN_BOUNDARY_COLUMN_SIDE1: u8 = 16;
    const BOOM_FRAME_SILENT: u32 = 621;
    const BOOM_FRAME_HELD: u32 = 1_241;
    const BOOM_FRAME_EMPTY: u32 = 605;
    const DEATH_FRAME_SILENT: u32 = 720;
    const DEATH_FRAME_HELD: u32 = 1_340;
    const DEATH_FRAME_EMPTY: u32 = 704;

    let rides = [
        (
            "buttons at rest",
            ride_with_trigger_rule(|_| false),
            BOOM_FRAME_SILENT,
            DEATH_FRAME_SILENT,
        ),
        (
            "held trigger",
            ride_with_trigger_rule(|v| v.gun_under_paddle_control),
            BOOM_FRAME_HELD,
            DEATH_FRAME_HELD,
        ),
        (
            "empty barrel",
            ride_with_trigger_rule(|v| v.gun_under_paddle_control && v.shells_in_flight == 0),
            BOOM_FRAME_EMPTY,
            DEATH_FRAME_EMPTY,
        ),
    ];

    for (name, ride, boom_frame, death_frame) in rides {
        let boom = ride
            .boom
            .unwrap_or_else(|| panic!("{name}: the ride never armed the gun-destroy timer"));
        assert_eq!(
            boom.frame, boom_frame,
            "{name}: the saboteur no longer reaches the gun on the frame the ledger carries"
        );
        assert_eq!(
            boom.timer, GUN_TIMER_AT_BOOM,
            "{name}: the explode edge no longer reloads $64 and DEC's to $63 on the same frame"
        );
        assert_eq!(
            ride.death.0,
            boom.frame + GUN_TIMER_FRAMES,
            "{name}: the death is no longer the explode edge plus the timer's {} frames",
            GUN_TIMER_FRAMES
        );
        assert_eq!(
            ride.death.0, death_frame,
            "{name}: the death frame the ledger quotes moved"
        );
        assert_eq!(
            boom.frags_before, 0,
            "{name}: fragments were already alive before the burst, so the burst is not theirs"
        );
        assert_eq!(
            boom.frags_at, BURST_FRAGMENTS,
            "{name}: explode_gun no longer pushes its own burst"
        );
        assert_eq!(
            (boom.first_column, boom.last_column),
            (BURST_FIRST_COLUMN, BURST_LAST_COLUMN),
            "{name}: the burst no longer lands in the gun's own two columns"
        );
        assert_eq!(
            (boom.fliers, boom.paras, boom.bombs),
            (0, 0, 0),
            "{name}: something was alive on the explode frame — a bomb retired there would be \
             the bomb hit leg's $FF, not the walker's"
        );
        assert!(
            (1..=2).contains(&boom.side),
            "{name}: no saboteur was on the ground, so who armed the timer?"
        );
        if name == "held trigger" {
            assert_eq!(
                boom.side, 1,
                "the held-trigger walker is no longer the side-1 arrival"
            );
            assert_eq!(
                boom.walker_column, GUN_BOUNDARY_COLUMN_SIDE1,
                "the side-1 walk no longer stops the gun's game on column {GUN_BOUNDARY_COLUMN_SIDE1}"
            );
        }
        if name == "buttons at rest" {
            // The point of the batch, stated as an equation rather than as a pin: the frame
            // every whole-life witness in this module quotes is the arrival plus the timer.
            assert_eq!(
                boom.frame + GUN_TIMER_FRAMES,
                DEATH_FRAME_SILENT,
                "P142a's 720 is no longer the arrival plus the gun timer"
            );
        }
    }
}

/// The port position whose derived count reads back as `angle`, built from the domain's own
/// chain: [`paddle_count_for_angle`](sabotage_domain::paddle_count_for_angle) inverts
/// [`read_paddle_value`](sabotage_domain::read_paddle_value);
/// [`paddle_window_for_count`](sabotage_domain::paddle_window_for_count) gives the one-shot
/// window whose poll count is exactly that count; and the last divide is the **machine** layer's
/// [`PADDLE_SCALE`](apple2_machine::bus::PADDLE_SCALE) — the bus's own conversion from a one-shot
/// timeout into a port position, and deliberately not the domain's business.
///
/// 【P162b】replaced the inline `0x34 / +8 / <<2 / +2 / 11 / +5` arithmetic, a second copy of a
/// reading the domain already owns. The two agree wherever the aiming laws can point: the fan is
/// [`GUN_ANGLE_MIN`](sabotage_domain::GUN_ANGLE_MIN)`..=[`GUN_ANGLE_MAX`](sabotage_domain::GUN_ANGLE_MAX)
/// and every one of those angles round-trips
/// (`every_aimable_angle_has_a_count_that_answers_it` in `sabotage-domain`). They differ in one
/// place, angle 0, where a destroyed gun's ask folds onto the floor's and both counts read back
/// `$04` (`the_destroyed_guns_angle_is_answered_with_the_floors_count`).
fn port_for_angle(angle: u8) -> f64 {
    let count = sabotage_domain::paddle_count_for_angle(angle)
        .expect("the aiming laws only ask for angles inside the fan");
    f64::from(sabotage_domain::paddle_window_for_count(count)) / apple2_machine::bus::PADDLE_SCALE
}

/// 【P152a】第一次有玩家把伞兵打在半空——因为**手**换成了一条只读模型记录的瞄准律。
///
/// P151a 把死因钉成了机制（死＝引爆边界＋99，而引爆者是走到炮界列的**破坏者**），P150a 又量到
/// "扳机怎么按"最多只值 600 帧。这条律不问扳机，问的是**打谁**：破坏者是落了地的伞兵，所以
/// 唯一窗口在伞兵落地之前 ⇒ 目标＝行号最大的那个已离机的伞兵，没有伞兵时才退到最低的飞机。
/// 角度不求三角函数：[`SHELL_DELTA_TABLE`](sabotage_domain::SHELL_DELTA_TABLE) 是一张**单位扇面**
/// ——49 个可瞄角度的合速度全都是 256/256 长（本批第一条 assert）——所以点积最大就是夹角最小。
/// port 由 [`port_for_angle`] 反推（`read_paddle_value` 的逆），49 格逐格往返本批钉住。
///
/// 扳机律**原封不动**沿用 P150a 那两条 ⇒ 这是一次只换一个变量的实验：
/// * 空膛律：死在 **1,282**（不瞄准的同一扳机是 704，**+578**）；
/// * 按住律：死在 **2,033**（不瞄准 1,340，**+693**），367 发、**12 个伞兵**（第一只 f151）＋12 架飞机。
///
/// 两条瞄准律死在**同一个现场** `(1,$04,$04,1,[$34,$04])`，而 P150a 两条不瞄准的现场互不相同——
/// 死亡现场是**手**的指纹，不是扳机的。附带一枚正面证人：两条都抓在 `$5B28`=2、破坏者**列 21**
/// ＝side-2 的炮界列，正是 P151a 承认缺着的那一条。合计 **3,317** 个边界（本台账最宽），
/// 每帧 `diff_fields` 全空＋整页 8,192 字节逐字节相同。
///
/// 没证：① `$42E0` 仍全程 0——波次推进要一条命活到 ~5,000 帧，这里最远 2,033；② 律仍住在测试里，
/// 域里没有 `PlayerPolicy`；③ 瞄准读的是实体记录，不是页面（"看到"还不是"画出来的"）；
/// ④ 一粒种子、一套 `RestartInput`；⑤ 残差一分未减（零规则改动，`PIN_FINAL_STATE` 未重钉）；
/// ⑥ 手是**滞后**的：只有 49.8% 的瞄准边界真的落在了要的角度上，最差差 40 格（炮每帧只走 4 格），
/// 本批不解释这条滞后值多少帧。
#[test]
fn a_player_that_aims_at_what_is_falling_doubles_the_guns_life() {
    /// 不瞄准的空膛律（P150a）。
    const DEATH_FRAME_UNAIMED_SPARSE: u32 = 704;
    /// 不瞄准的按住律（P150a）。
    const DEATH_FRAME_UNAIMED_DENSE: u32 = 1_340;
    const DEATH_FRAME_AIMED_SPARSE: u32 = 1_282;
    const DEATH_FRAME_AIMED_DENSE: u32 = 2_033;
    /// `explode_gun` 装 `$64` 再被同一帧的尾巴 DEC 成 `$63`，之后 99 次 DEC 才离开 `MAIN`。
    const GUN_TIMER_FRAMES: u32 = 99;
    /// 两条瞄准律共用的死亡现场：`$42DF`、`$42E1`、`$42EA`、`$42DE`、`$42DB`。
    const SCENE_AIMED: (u8, u8, u8, u8, [u8; 2]) = (1, 0x04, 0x04, 1, [0x34, 0x04]);
    /// P150a 两条不瞄准的现场，用来证明"现场跟着手走"。
    const SCENE_UNAIMED_SPARSE: (u8, u8, u8, u8, [u8; 2]) = (1, 0x17, 0x23, 1, [0x34, 0x17]);
    const SCENE_UNAIMED_DENSE: (u8, u8, u8, u8, [u8; 2]) = (1, 0x34, 0x1b, 1, [0x34, 0x34]);
    /// side-2 的炮界列（side-1 是 16）。
    const GUN_BOUNDARY_COLUMN_SIDE2: u8 = 21;
    const PARA_KILLS_DENSE: usize = 12;
    const FLIER_KILLS_DENSE: usize = 12;
    const FIRST_PARA_KILL: u32 = 151;

    // ── 律自己的几何：先不跑板子 ────────────────────────────────────────────────────────
    // ★读数一：扇面是单位的。这条之所以承重，是因为 [`angle_aimed_at`] 只比点积、不比夹角，
    // 而"点积最大＝夹角最小"只有在各矢量等长时才成立。
    for angle in sabotage_domain::aimable_angles() {
        let (vx, vy) = flight_vector(angle);
        let squared = i64::from(vx) * i64::from(vx) + i64::from(vy) * i64::from(vy);
        assert!(
            (65_025..=66_049).contains(&squared),
            "angle {angle} is no longer a unit vector on the fan: {squared}"
        );
    }
    // ★读数二：反函数是满射的——49 个可瞄角度每个都有一个 port 位置，其派生计数被
    // `read_paddle_value` 归一化回**同一个**角度。这条是"手能把炮指到律要的角度"的地基。
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    for angle in sabotage_domain::aimable_angles() {
        assert_eq!(
            read_paddle_value(count_of(port_for_angle(angle))),
            angle,
            "angle {angle} has no paddle position"
        );
    }
    // 列→像素的反向：`x_pixel_to_column` 是 `pixel / 7 + 1`。
    assert_eq!(column_centre_pixel(1), 3);
    assert_eq!(column_centre_pixel(40), 276);
    // ★读数三：律在四个方向上给出机器自己的极限角。`muzzle_at(28)` = (127,156) 是炮口在头顶时
    // 站的地方；正右方水平⇒扇面最平的那格 4，正左方水平⇒52，右前 45°⇒14。
    let overhead = muzzle_at(28).expect("the tracking range has a muzzle");
    assert_eq!(overhead, (127, 156));
    assert_eq!(muzzle_at(0), None);
    assert_eq!(angle_aimed_at(overhead, (127, 116)), Some(27));
    assert_eq!(angle_aimed_at(overhead, (279, 156)), Some(4));
    assert_eq!(angle_aimed_at(overhead, (0, 156)), Some(52));
    assert_eq!(angle_aimed_at(overhead, (199, 84)), Some(14));
    // 正上方是**三格平台**上的平手：27/28/29 的竖直分量都是 256，只有水平分量在差，而目标的
    // 水平差是 0 ⇒ 点积完全相等，律取最小那格。钉住它，免得以后有人把这条当成 bug。
    assert_eq!(flight_vector(27).1, flight_vector(28).1);
    assert_eq!(flight_vector(28).1, flight_vector(29).1);
    assert_ne!(flight_vector(27).0, flight_vector(29).0);
    // 扇面只朝上：炮口以下的东西**没有**任何角度能指到——伞兵一旦落到炮口那一行以下，
    // 弹壳就再也够不着它了。这条就是"必须在落地前打"的几何版。
    assert_eq!(angle_aimed_at(overhead, (127, 170)), None);

    // ── 两条律，只换手 ─────────────────────────────────────────────────────────────────
    let aim = |view: &HandView| match aim_at_the_nearest_threat(view) {
        Some(angle) => Command {
            port: port_for_angle(angle),
            aimed: Some(angle),
        },
        // 没有可打的东西就**握住**当前角度：仍是一个真实 port 位置，不是冻住的计数。
        None => Command {
            port: port_for_angle(view.sight.gun_angle()),
            aimed: None,
        },
    };
    let (sparse, sparse_notes) = ride_with_laws(aim, |v| {
        v.gun_under_paddle_control && v.shells_in_flight == 0
    });
    let (dense, dense_notes) = ride_with_laws(aim, |v| v.gun_under_paddle_control);

    for (name, ride, notes, unaimed, death_frame) in [
        (
            "sparse",
            &sparse,
            &sparse_notes,
            DEATH_FRAME_UNAIMED_SPARSE,
            DEATH_FRAME_AIMED_SPARSE,
        ),
        (
            "dense",
            &dense,
            &dense_notes,
            DEATH_FRAME_UNAIMED_DENSE,
            DEATH_FRAME_AIMED_DENSE,
        ),
    ] {
        // ★读数四：同一枚扳机律，换了手就晚死一大截。
        assert_eq!(
            ride.death.0, death_frame,
            "{name}: the aimed ride no longer dies where the board put it"
        );
        assert!(
            ride.death.0 > unaimed * 3 / 2,
            "{name}: aiming stopped buying most again another life: {} vs the {unaimed} it survives unaimed",
            ride.death.0
        );
        // P151a 那条律在新手下仍然成立：死＝引爆＋99。
        let boom = ride.boom.expect(name);
        assert_eq!(
            ride.death.0,
            boom.frame + GUN_TIMER_FRAMES,
            "{name}: the aimed death is no longer the explode edge plus the gun timer"
        );
        // ★读数五：P151a 缺的那枚正面证人——side 2 的界列 21，两条都抓到了。
        assert_eq!(
            (boom.side, boom.walker_column),
            (2, GUN_BOUNDARY_COLUMN_SIDE2),
            "{name}: the aimed rides stopped witnessing side 2's boundary column"
        );
        // 凶手仍然不是撞击：引爆帧上飞机／伞兵／炸弹全 0，那 14 枚破片是爆炸自己的。
        assert_eq!(
            (boom.fliers, boom.paras, boom.bombs),
            (0, 0, 0),
            "{name}: something was alive on the aimed explode frame"
        );
        assert_eq!(
            (boom.frags_before, boom.frags_at),
            (0, 14),
            "{name}: the burst on the aimed explode frame is no longer the gun's own"
        );
        assert_eq!(
            ride.death.1, SCENE_AIMED,
            "{name}: the aimed death scene moved off the barrel the law parks"
        );
        assert_ne!(
            ride.death.1, SCENE_UNAIMED_SPARSE,
            "{name}: the aimed scene stopped being distinguishable from P150a's sparse scene"
        );
        assert_ne!(
            ride.death.1, SCENE_UNAIMED_DENSE,
            "{name}: the aimed scene stopped being distinguishable from P150a's dense scene"
        );
        // 波次推进仍然没走到。
        assert_eq!(
            ride.max_difficulty, 0,
            "{name}: the aimed ride reached a difficulty step, which the ledger has never seen"
        );
        // 【P153a】控制组：没打过提前量的那两条手，波次翻转**从未**武装——`$42DA` 全程 0、
        // 预算一次没空、没有一枚炸弹活过。新读的两枚字段在这里只当控制用，不额外跑带子。
        assert_eq!(
            ride.max_bomber_mode, 0,
            "{name}: the un-led ride armed the bomber phase, which P153a credits to the lead"
        );
        assert_eq!(
            ride.first_bomb, None,
            "{name}: the un-led ride produced a live bomb"
        );
        assert!(
            notes.aimed > notes.held,
            "{name}: the law named a target on fewer boundaries than it held"
        );
        assert!(
            notes.on_target < notes.aimed,
            "{name}: the barrel no longer lags behind the ask, which the P141a 4-per-frame slew forbids"
        );
    }

    // ★读数六：只有密那个玩家真的把伞兵打在了半空——12 次"活伞兵变死＋同帧上分"，
    // 而落地不会上分，所以这两件事被同一枚分差分开。稀疏律一发一飞，只来得及打下一只。
    assert_eq!(
        dense.para_kills.len(),
        PARA_KILLS_DENSE,
        "the aimed dense ride no longer shoots down {PARA_KILLS_DENSE} paratroopers: {:?}",
        dense.para_kills
    );
    assert_eq!(
        dense.para_kills.first().copied(),
        Some(FIRST_PARA_KILL),
        "the first paratrooper the law shot down moved off frame {FIRST_PARA_KILL}: {:?}",
        dense.para_kills
    );
    assert_eq!(
        dense.flier_kills.len(),
        FLIER_KILLS_DENSE,
        "the aimed dense ride no longer shoots down {FLIER_KILLS_DENSE} aircraft: {:?}",
        dense.flier_kills
    );
    assert_eq!(
        (sparse.para_kills.as_slice(), sparse.flier_kills.as_slice()),
        ([736].as_slice(), [372].as_slice()),
        "the aimed sparse ride's two kills are no longer one para and one flier"
    );
    // 按住律的发射天花板没被手动摇（P150a：`$42D8` 12 格 ÷ 每帧最多三次轮询）。
    assert_eq!(
        dense.shots.len(),
        367,
        "the aimed dense ride no longer got 367 shots out of the board"
    );
    assert!(
        dense
            .shots
            .windows(2)
            .all(|w| w[1].saturating_sub(w[0]) >= 4),
        "a shot landed inside $42D8's floor on the aimed dense ride"
    );
    assert_eq!(
        sparse.max_census, 1,
        "the empty-barrel law no longer keeps one shell in the air at a time"
    );
    assert_eq!(
        dense.max_census, 8,
        "the aimed dense ride no longer filled all eight shell records"
    );
    // 现场跟着手走：两条瞄准律同现场。
    assert_eq!(
        sparse.death.1, dense.death.1,
        "two aimed rides stopped dying on the same scene"
    );
    // 语料规模：本台账最宽的一条。
    assert_eq!(
        sparse.boundaries + dense.boundaries,
        3_317,
        "the aimed corpus is no longer the widest in the ledger"
    );
}

/// 【P153a】提前量把一条命买过了那条线——这条**手柄语料系**（P137a–P152a）第一次活到波次
/// 翻转，而杀死这条命的不再是破坏者，是**炸弹自己**。
///
/// P152a 承认自己的手是**滞后**的（49.8% 的瞄准边界落在要的角度上，最差差 40 格），并留下一问：
/// 这条滞后值多少帧。这一批改**只换准星**回答它——挑目标与 P152a 一字不差（行号最大的已离机伞兵，
/// 没伞才退到最低的飞机），只是把准星从"它现在这行"换成"弹壳**飞到的那一刻**它会在的那行"
/// （[`lead_the_nearest_threat`]：提前量＝记录自己的行速度 × 弹壳飞行帧数）。扳机律仍是 P150a 的
/// 按住律，port 仍是 [`port_for_angle`] 的反推 ⇒ 与 P152a 的 dense 带只差一个变量。
///
/// 板子答：**一条命 5,219 帧**（P152a 的 2,033 的 2.6 倍；带子在第一枚 `KEYLOOP` 结束，中途没有
/// 重启 ⇒ "门槛是一条命不断"在这里是构造，不是修辞）：
/// * `$42E3:$42E2` 爬到 **$02FF**（767）后归零、`$42EF` 走到 **5**，然后在**第 4,637 帧**第一次
///   翻转出 `$42DA = $64`。P152a 口径修正那笔算术（`$42E2` 走满 256 进 `$42E3` 一格、`$42E3` 到 3
///   翻一次波次、`$42EF` 到 6 才走 `$4113` 那条武装线 ⇒ 3×256×6＝4,608 个**进帧首的帧**）与实测
///   只差 29 帧；武装帧上读到的 `$42EF` 就是 **1**、`$42DB` 就是 **4** ＝ `(difficulty+1)*4`，
///   正是帧首自己那两笔写，而全程**没有任何 `park_*`**；
/// * ★这条线**不是本台账第一次被跨过**，要先说清：静局 bot 带早就自己挣到过波——【P127a】
///   `$42DA != 0` 的边界 **663／432**（0x8ACE／0x291B）、峰值恰好 `$64`，【P129a】latch 起在
///   **f7,066／f4,637**、预算武装 4、游程内最低 2／1。**本批新的是把"玩家自己摇手柄"这条轴接到
///   那条线上**：`domain_paddle_band_tests` 这一系从 P137a 到 P152a 每一条命都死在 2,033 帧以内，
///   从没在自己的带子上见过 `$42DA` 非零、没见过预算被花、没见过活炸弹。而这条带的武装帧
///   **4,637 与【P129a】静局带量到的同一帧**，V2／V3 两条不同玩法也在同一帧武装 ⇒ **武装帧归帧首
///   自己的计数器**（与【P132a】那笔独立算术互相印证），手只决定**活不活得到那一帧**；
/// * 这条手柄带上预算第一次被花掉：最低到 **1**，第 **4,922** 帧第一次有**活的炸弹**，同时最多
///   **2** 枚；
/// * ★而这条命的死法换了人：`$42E8` 被装过**两次** `$FF`（**5,072／5,120**），第一次的 99 帧
///   倒数没走完（5,072＋99＝5,171，命却活到 5,219）⇒ 死＝**最后一次**引爆＋99。两次引爆时
///   `$5B28` 都是 **0**（地上没有破坏者，`$5B29` 也读 0），而第一次引爆的边界上还有一枚**活炸弹**
///   ——写 `$FF` 的是炸弹自己的引爆尾（[`bomb_detonation_step`](sabotage_domain::bomb_detonation_step)
///   三笔写里的第三笔）。【P151a】当年只用"引爆帧上 bomb 全 0"**排除**过这条腿，从没正面见过它；
///   死亡现场也跟着换：P152a 的 `(1,$04,$04,1,[$34,$04])` → `(1,$18,$18,1,[$34,$18])`（炮一直在
///   追着伞兵转，不再停在 `$04`）。
///
/// 916 发、37 个伞兵、82 架飞机，每帧 `diff_fields` 全空＋整页 8,192 字节逐字节相同
/// （**5,220** 个边界＝本台账最宽的一条，比 P152a 的 3,317 宽一半）。
///
/// ★功劳归提前量，不归"打得更小心"：同一批 `#[ignore]` 探针（[`p153_probe_sharper_hand`]）里
/// 只换挑目标（跳过够不着的）而**不打提前量**⇒ 死在 **1,215**，比 P152a 还**早** 818 帧；
/// 提前量＋跳目标 ⇒ 5,072。而滞后至今没治好：落在要的角度上仍只有 49.4%，最差差 **34** 格——
/// 提前量改的是**瞄哪里**，不是炮转得多快（P141a 每帧 4 格）。
///
/// 没证：① `$42E0` 难度**仍然全程 0**——**本批没有推翻【P129a】"复位从未被允许"**：预算只花到 1、
/// 没归零，`$40C9`→`$40DD` 这条链在玩家带子上依然没跑过，预算也因此只有 `(0+1)*4`＝4 这一档；
/// ② 这条律自己**不躲炸弹**（这条命正是被炸弹收走的）：引爆尾对任何引爆的炸弹都写 `$FF`，本批
/// 不证机器在别处还有距离／列门，也不证"躲炸弹"值多少帧；③ 一粒种子（`booted_machine(0)`）、
/// 一套 `RestartInput`；④ 律住在测试里，域里没有 `PlayerPolicy`；⑤ 残差一分未减（零规则改动，
/// `PIN_FINAL_STATE` 未重钉）；⑥ [`LEAD_PIXELS_PER_FLIGHT_FRAME`](sabotage_domain::LEAD_PIXELS_PER_FLIGHT_FRAME) 是**测试**对着 P150a 那 21 帧飞行挑的
/// 粗估，不是机器的弹道积分；⑦ 瞄的仍是实体记录，不是页面。
#[test]
fn leading_the_falling_row_reaches_the_wave_flip_the_player_caused() {
    /// 提前量那条律的死帧——P152a 的 2,033 换成 5,219。
    const DEATH_FRAME_LEAD: u32 = 5_219;
    /// `explode_gun` 装 `$64` 再由同一帧的尾巴 DEC，99 次之后离开 `MAIN`（P151a）。
    const GUN_TIMER_FRAMES: u32 = 99;
    /// 帧首计数器摸到过的最高值：`$42E3:$42E2` = `$02FF`，再走一帧就归零并 `wave++`。
    const MODE_COUNTER_TOP: u16 = 0x02_ff;
    /// 算术：`$42E2` 走满 256 帧进 `$42E3` 一格，`$42E3` 到 3 翻一次波次，`$42EF` 到 6 才武装。
    const HEAD_FRAMES_PER_MODE_BYTE: u32 = 256;
    const MODE_BYTES_PER_WAVE: u32 = 3;
    const WAVES_PER_BOMBER_ARM: u32 = 6;
    const ARITHMETIC_HEAD_FRAMES: u32 =
        HEAD_FRAMES_PER_MODE_BYTE * MODE_BYTES_PER_WAVE * WAVES_PER_BOMBER_ARM;
    /// 武装之前波次计数器最高走到 5（武装那一帧它自己被写回 1）。
    const WAVES_REACHED: u8 = 5;
    const FIRST_BOMBER_PHASE_FRAME: u32 = 4_637;
    /// 帧首写进 `$42DA` 的那枚字节。
    const BOMBER_PHASE_BYTE: u8 = 100;
    /// 武装帧上 `$42EF`／`$42DB` 读到的正是翻转自己的两笔写：`wave ← 1`、预算 ← `(0+1)*4`。
    const WAVE_ON_ARM_FRAME: u8 = 1;
    const DROP_BUDGET_WRITTEN: u8 = 4;
    /// 预算在这条手柄带上被花到的最低值。【P129a】的静局带量到 2／1，这条量到 1，两处都没归零
    /// ⇒【P131a】"预算从不见底"这条否定测量在两条轴上都仍然成立。
    const MIN_DROP_BUDGET_SEEN: u8 = 1;
    const FIRST_BOMB_FRAME: u32 = 4_922;
    const MAX_LIVE_BOMBS: usize = 2;
    const PARA_KILLS: usize = 37;
    const FLIER_KILLS: usize = 82;
    const SHOTS: usize = 916;
    const FIRST_SCORE_FRAME: u32 = 103;
    /// 最差角差：P152a 是 40，提前量只把它压到 34。
    const WORST_ANGLE_ERROR: u8 = 34;
    /// 纯帧首算术与实测之间允许的距离：`$40FD` 每 768 个帧首帧插一次 `delay ← 6`。
    const ARITHMETIC_SLACK_FRAMES: u32 = 48;
    /// 这条命上 `$42E8` 被装 `$FF` 的次数（每装一次，边界上读到 `$63`）。
    const ARMS_ON_LED_RIDE: usize = 2;
    /// 新的死亡现场：`$42DF`、`$42E1`、`$42EA`、`$42DE`、`$42DB`。P152a 那五条里炮停在
    /// `$04`（被撞死在原地），这一批停在 `$18`——炮一直在追着伞兵转，只剩 port 还钳在 `$34`。
    const SCENE_LED: (u8, u8, u8, u8, [u8; 2]) = (1, 0x18, 0x18, 1, [0x34, 0x18]);

    let (ride, notes) = ride_with_laws(
        |view| match lead_the_nearest_threat(view) {
            Some(angle) => Command {
                port: port_for_angle(angle),
                aimed: Some(angle),
            },
            None => Command {
                port: port_for_angle(view.sight.gun_angle()),
                aimed: None,
            },
        },
        |view| view.gun_under_paddle_control,
    );

    // ★读数一：一条命活过了那条线。这是**一条命**——带子在第一枚 `KEYLOOP` 上就结束，
    // 中途没有重启，所以 P152a 说的"门槛是一条命不断"这里不是修辞，是构造。
    assert_eq!(
        ride.death.0, DEATH_FRAME_LEAD,
        "the led ride no longer dies where the board put it"
    );
    assert_eq!(
        ride.boundaries,
        usize::try_from(DEATH_FRAME_LEAD).unwrap_or(usize::MAX) + 1,
        "the led ride is no longer one uninterrupted life"
    );
    // ★读数七：P151a 那条"死＝引爆＋99"仍然成立，但**引爆的人换了**，而且这条命上第一次
    // 有一次倒数**没走完**：`$42E8` 在这条带上被装过两次 `$FF`（5,072／5,120），第一次的 99
    // 次 DEC 还剩 48 帧就被第二次重装 ⇒ 死＝**最后一次**引爆＋99。
    assert_eq!(
        ride.arms.len(),
        ARMS_ON_LED_RIDE,
        "the led ride is no longer armed twice: {:?}",
        ride.arms
    );
    let fatal = ride
        .arms
        .last()
        .expect("the led ride died without an explode edge");
    assert_eq!(
        ride.death.0,
        fatal.frame + GUN_TIMER_FRAMES,
        "the led death is no longer the **last** explode edge plus the gun timer"
    );
    let first_arm = ride
        .arms
        .first()
        .expect("the led ride never armed the gun timer");
    assert_ne!(
        first_arm.frame + GUN_TIMER_FRAMES,
        ride.death.0,
        "the first explode edge kills again, which is what P151a/P152a measured"
    );
    // 两次引爆都不是 P151a 那个走到炮界列的破坏者：`$5B28` 全程 0（地上没有破坏者）、
    // 它的列也读 0；而第一次引爆的边界上**还有一枚活炸弹**——写 `$FF` 的是炸弹自己的引爆
    // 尾巴（[`bomb_detonation_step`](sabotage_domain::bomb_detonation_step) 三笔写里的第三笔）。
    for arm in &ride.arms {
        assert_eq!(
            (arm.side, arm.walker_column),
            (0, 0),
            "a saboteur armed the led ride again: {arm:?}"
        );
    }
    assert_eq!(
        first_arm.bombs, 1,
        "the first arm no longer happens with a bomb live: {first_arm:?}"
    );
    // 死亡现场跟着换：P152a 那五枚 `(1,$04,$04,1,[$34,$04])` 在这一批成了 `(1,$18,$18,1,[$34,$18])`
    // ——炮一直在追伞兵，不再停在 `$04`（port 仍钳在 `$34`）。
    assert_eq!(
        ride.death.1, SCENE_LED,
        "the led death scene moved off the one the bomb-armed ride leaves"
    );

    // ★读数二：帧首自己的计数器爬到了自己的顶——`$02FF` 再走一帧就是归零＋`wave++`。
    assert_eq!(
        ride.max_mode_counter, MODE_COUNTER_TOP,
        "the frame head's own mode counter no longer reaches its wrap ceiling"
    );
    assert_eq!(
        ride.max_wave, WAVES_REACHED,
        "the wave counter no longer climbs to {WAVES_REACHED} before the flip writes it back"
    );

    // ★读数三：波次翻转第一次由玩家打出，且发生帧与那笔算术对得上。
    assert_eq!(
        ride.first_bomber_phase,
        Some(FIRST_BOMBER_PHASE_FRAME),
        "$42DA no longer leaves zero on the frame the frame head's own flip puts it on"
    );
    assert!(
        (ARITHMETIC_HEAD_FRAMES..ARITHMETIC_HEAD_FRAMES + ARITHMETIC_SLACK_FRAMES)
            .contains(&FIRST_BOMBER_PHASE_FRAME),
        "the arm frame drifted off the arithmetic: {FIRST_BOMBER_PHASE_FRAME} outside \
         {ARITHMETIC_HEAD_FRAMES}..+{ARITHMETIC_SLACK_FRAMES}"
    );
    assert_eq!(
        ride.max_bomber_mode, BOMBER_PHASE_BYTE,
        "the frame head no longer arms $42DA with $64"
    );
    // 武装帧上读到的就是翻转自己的两笔写，而不是任何人的残余。
    assert_eq!(
        ride.wave_at_phase,
        Some(WAVE_ON_ARM_FRAME),
        "the arm boundary no longer reads the wave byte the flip just wrapped"
    );
    assert_eq!(
        ride.drop_budget_at_phase,
        Some(DROP_BUDGET_WRITTEN),
        "the arm boundary no longer reads (difficulty+1)*4 written by the flip itself"
    );

    // ★读数四：预算被花掉，炸弹真的活了——P131a 那条"预算从不满"的否定测量到此翻案。
    assert_eq!(
        ride.min_drop_budget, MIN_DROP_BUDGET_SEEN,
        "the drop budget is no longer spent down to {MIN_DROP_BUDGET_SEEN}"
    );
    assert_eq!(
        ride.first_bomb,
        Some(FIRST_BOMB_FRAME),
        "no live bomb appeared on the led ride"
    );
    assert_eq!(ride.max_bombs, MAX_LIVE_BOMBS, "the live bomb census moved");

    // ★读数五：难度这条轴**仍然**没被摸到——这正是预算只有 4 这一档的原因。【P154a】的三枚
    // 控制都挂在这里：不先打炸弹的那条律既没把下落预算花到底，也没让 `$42E0` 抬起来，而打上
    // 炸弹的那条两条都做到了——变的只有"先打谁"这一个变量。
    assert_eq!(
        ride.max_difficulty, 0,
        "the un-bombed ride lifted $42E0, which only the bomb-shooting law has done"
    );
    assert_eq!(
        ride.first_budget_zero, None,
        "the un-bombed ride spent the drop budget to 0, which is what opens $40C9"
    );
    assert!(
        ride.difficulty_steps.is_empty(),
        "the un-bombed ride ran the $40C9->$40DD chain: {:?}",
        ride.difficulty_steps
    );

    // ★读数六：战果与那条没被治好的滞后。
    assert_eq!(
        ride.para_kills.len(),
        PARA_KILLS,
        "the led ride no longer shoots down {PARA_KILLS} paratroopers: {:?}",
        ride.para_kills
    );
    assert_eq!(
        ride.flier_kills.len(),
        FLIER_KILLS,
        "the led ride no longer shoots down {FLIER_KILLS} aircraft"
    );
    assert_eq!(
        ride.shots.len(),
        SHOTS,
        "the led ride no longer got {SHOTS} shots out of the board"
    );
    assert!(
        ride.shots
            .windows(2)
            .all(|w| w[1].saturating_sub(w[0]) >= 4),
        "a shot landed inside $42D8's floor on the led ride"
    );
    assert_eq!(
        ride.gains.first().map(|g| g.0),
        Some(FIRST_SCORE_FRAME),
        "the first score the led ride earned moved off frame {FIRST_SCORE_FRAME}"
    );
    assert_eq!(
        notes.worst_error, WORST_ANGLE_ERROR,
        "the lead no longer leaves the barrel's worst lag at {WORST_ANGLE_ERROR}"
    );
    assert!(
        notes.on_target * 2 < notes.aimed,
        "the led barrel suddenly lands on more than half its asks, which the P141a \
         4-per-frame slew forbids: {}/{}",
        notes.on_target,
        notes.aimed
    );
}

/// 【P154a】P153a's V2 ride with **one** variable changed — the hand points at a falling bomb
/// before it points at anything else ([`shoot_the_bombs_first`]) — and the ride that finally
/// answers the question 【P129a】 left open: what does it take for the drop budget to bottom
/// out, which is the only thing that ever lets the frame head lift the difficulty?
///
/// | ride | what the hand does first | death | budget floor | `$42E0` |
/// | --- | --- | --- | --- | --- |
/// | 【P153a】V2 | the lowest falling para | 5,219 | 1 | 0 |
/// | 【P154a】V4 | the lowest live **bomb** | **5,282** | **0** at f5,132 | **1** at f5,133 |
///
/// ★The headline is not the 63 frames. ★It is that the budget reached 0 and `$40DD` ran one
/// boundary later **on a player's own hands**: 【P129a】 named the gate and never saw it close,
/// 【P131a】 read 33,869 boundaries with the budget never at 0, and 【P132a】 only got the step
/// by handing the domain [`park_bomb_drop_budget`](sabotage_domain::Game::park_bomb_drop_budget)
/// — nothing here parks anything. ★The mechanism is worth spelling out because it runs
/// backwards from intuition: shooting a bomb does **not** save the budget (the byte is spent
/// when the bomb is dropped, not when it lands), so what the bomb-shooting law buys is life,
/// and a longer life is precisely what spends all four drops of a wave.
#[test]
fn a_player_that_shoots_the_bombs_spends_the_whole_drop_budget_and_lifts_the_difficulty() {
    /// Death is the last detonation plus the gun timer, 【P151a】's rule, re-witnessed here.
    const GUN_TIMER_FRAMES: u32 = 99;
    const DEATH_FRAME_BOMB_FIRST: u32 = 5_282;
    /// The widest band the ledger has ridden: 5,282 frames plus the death boundary.
    const BOUNDARIES_BOMB_FIRST: usize = 5_283;
    /// 【P153a】's V2 death, quoted as the control: the bomb-first law buys 63 frames, which is
    /// **not** what this witness is for.
    const DEATH_FRAME_LED_P153A: u32 = 5_219;
    /// The wave armed on the frame the frame head's own counter puts it on — the same frame
    /// 【P129a】 measured on a quiet board and 【P153a】 measured on the player's hands. Pointing
    /// at bombs does not buy it, and cannot.
    const FIRST_BOMBER_PHASE_FRAME: u32 = 4_637;
    const FIRST_BOMB_FRAME: u32 = 4_922;
    /// ★The boundary the drop budget read 0, and the boundary the late entry answered it on.
    /// One frame apart: the frame head reads the gate, the next frame head falls through it.
    const FIRST_BUDGET_ZERO_FRAME: u32 = 5_132;
    const DIFFICULTY_LIFT_FRAME: u32 = 5_133;
    const DIFFICULTY_REACHED: u8 = 1;
    /// 【P132a】 measured these two bytes on a parked boundary: the tables at difficulty 1. The
    /// constants come from the domain's own tables, so the equation pins table against board.
    const PARA_THRESHOLD_AT_DIFFICULTY_ONE: u8 = sabotage_domain::rules::PARA_THRESHOLDS[1];
    const FLIER_THRESHOLD_AT_DIFFICULTY_ONE: u8 = sabotage_domain::rules::FLIER_THRESHOLDS[1];
    /// The bomb the hand reached before the floor did. 【P152a】's column arithmetic and
    /// 【P153a】's lead are what made that possible; the row is the last one the boundary showed.
    const BOMB_SHOT_DOWN_FRAME: u32 = 4_966;
    const BOMB_SHOT_DOWN_LAST_ROW: u8 = 137;
    /// What the wave flip armed the budget with at difficulty 0 — `(difficulty + 1) * 4`. The
    /// retirement lists are counted against it so that "the wave spent its whole budget" stays a
    /// statement about records, not only about the byte.
    const DROP_BUDGET_AT_DIFFICULTY_ZERO: u8 = 4;
    /// What the boundary paid on the frame the bomb record disappeared. ★Not the bomb's own
    /// bounty: the score hovers near zero because each shot costs a point, so this is "the
    /// boundary paid", witnessed only to show a retirement that paid is not the detonation
    /// leg's silence. The probe checks the frame is in neither kill list.
    const BOMB_SHOT_DOWN_PAYMENT: u16 = 19;
    /// The live-bomb census the bomb-first law holds the screen to. V2, aiming at paras, let
    /// two live bombs share the screen; this law never did.
    const MAX_LIVE_BOMBS: usize = 1;
    /// The lag 【P152a】/【P153a】 never cured, now measured against a target that moves sideways.
    const WORST_ANGLE_ERROR: u8 = 52;
    /// The death scene this law leaves: `$42DF`,`$42E1`,`$42EA`,`$42DE`,`$42DB`.
    const SCENE_BOMB_FIRST: (u8, u8, u8, u8, [u8; 2]) = (1, 0x10, 0x10, 1, [0x34, 0x10]);

    let dense = |v: TriggerView| v.gun_under_paddle_control;
    let (ride, notes) = ride_with_laws(
        |view| match shoot_the_bombs_first(view) {
            Some(angle) => Command {
                port: port_for_angle(angle),
                aimed: Some(angle),
            },
            None => Command {
                port: port_for_angle(view.sight.gun_angle()),
                aimed: None,
            },
        },
        dense,
    );

    // ★读数一（本台账第一次：玩家自己把下落预算花到底，帧头自己抬起了难度）。
    assert_eq!(
        ride.first_budget_zero,
        Some(FIRST_BUDGET_ZERO_FRAME),
        "$42DB no longer bottoms out on the ride that shoots bombs: it floor-ed at {}",
        ride.min_drop_budget
    );
    assert_eq!(
        ride.min_drop_budget, 0,
        "the drop budget is no longer spent to zero"
    );
    assert_eq!(
        ride.difficulty_steps.len(),
        1,
        "the late entry ran a different number of times: {:?}",
        ride.difficulty_steps
    );
    let lift = ride.difficulty_steps[0];
    assert_eq!(
        (lift.frame, lift.difficulty),
        (DIFFICULTY_LIFT_FRAME, DIFFICULTY_REACHED),
        "$42E0 no longer rises on the boundary right after the budget empties"
    );
    assert_eq!(
        lift.frame,
        FIRST_BUDGET_ZERO_FRAME + 1,
        "the step is no longer one boundary after the budget read 0"
    );
    // The shape 【P132a】 measured on a parked boundary, now earned: the same boundary clears
    // the wave it was standing on and reloads both thresholds at the new difficulty.
    assert_eq!(
        (lift.bomber_mode, lift.wave),
        (0, 0),
        "the late entry no longer cleared the wave it lifted the difficulty from: {lift:?}"
    );
    assert_eq!(
        (lift.para_threshold, lift.flier_threshold),
        (
            PARA_THRESHOLD_AT_DIFFICULTY_ONE,
            FLIER_THRESHOLD_AT_DIFFICULTY_ONE
        ),
        "the lift no longer loads the tables' entry 1: {lift:?}"
    );

    // ★读数二（弹壳能在引爆地板之上把一枚活炸弹抹掉——引爆尾的第一道门在那里根本不读记录）。
    assert_eq!(
        ride.bombs_shot_down.as_slice(),
        &[(
            BOMB_SHOT_DOWN_FRAME,
            BOMB_SHOT_DOWN_LAST_ROW,
            BOMB_SHOT_DOWN_PAYMENT,
        )][..],
        "the bomb the hand reached before the floor moved"
    );
    assert!(
        ride.bombs_shot_down
            .iter()
            .all(|(_, row, _)| *row < BOMB_CONTACT_FLOOR),
        "a bomb the law is credited with retiring was already at or below the floor: {:?}",
        ride.bombs_shot_down
    );
    assert!(
        ride.bombs_detonated
            .iter()
            .all(|(_, row)| *row >= BOMB_CONTACT_FLOOR),
        "a bomb retired itself below the floor the detonation tail gates on: {:?}",
        ride.bombs_detonated
    );
    // The wave's four drops, counted where the ledger can see them: one above the floor, three
    // at or below it. The budget says four; the two lists agree.
    assert_eq!(
        ride.bombs_shot_down.len() + ride.bombs_detonated.len(),
        usize::from(DROP_BUDGET_AT_DIFFICULTY_ZERO),
        "the wave's bomb retirements no longer add up to the budget the flip armed: {:?}",
        (
            &ride.bombs_shot_down,
            &ride.bombs_detonated,
            ride.min_drop_budget
        )
    );

    // ★读数三（躲是躲不掉的：这条律仍然死在引爆之后的第 99 帧上）。
    let last_arm = ride
        .arms
        .last()
        .unwrap_or_else(|| panic!("the bomb-first ride died without any detonation"));
    assert_eq!(
        ride.death.0,
        last_arm.frame + GUN_TIMER_FRAMES,
        "death is no longer the last detonation plus the gun timer"
    );
    assert_eq!(
        ride.death.0, DEATH_FRAME_BOMB_FIRST,
        "the bomb-first ride's death moved"
    );
    assert!(
        ride.arms.len() > 1,
        "a single detonation makes the countdown rule unfalsifiable"
    );
    assert_eq!(ride.death.1, SCENE_BOMB_FIRST, "the death scene moved");
    assert_eq!(ride.boundaries, BOUNDARIES_BOMB_FIRST, "band width moved");
    assert!(
        ride.death.0 > DEATH_FRAME_LED_P153A,
        "pointing at bombs no longer beats pointing at paras: {} vs {DEATH_FRAME_LED_P153A}",
        ride.death.0
    );
    assert_eq!(ride.max_bombs, MAX_LIVE_BOMBS, "the live bomb census moved");

    // ★读数四（武装帧仍然不是卖的东西——与【P153a】/【P129a】/【P132a】同一帧）。
    assert_eq!(
        ride.first_bomber_phase,
        Some(FIRST_BOMBER_PHASE_FRAME),
        "the arming frame moved, which no hand has ever bought"
    );
    assert_eq!(
        ride.first_bomb,
        Some(FIRST_BOMB_FRAME),
        "the first live bomb moved, which means the wave machinery moved"
    );

    // ★读数五（滞后没被治好，而且打横着走的目标让它更难看）。
    assert_eq!(
        notes.worst_error, WORST_ANGLE_ERROR,
        "the worst lag against a bomb is no longer what the probe recorded"
    );
    assert!(
        notes.on_target * 2 < notes.aimed,
        "the barrel suddenly lands on more than half its asks: {}/{}",
        notes.on_target,
        notes.aimed
    );
}

/// 【P153a】the four aiming laws side by side, kept `#[ignore]` so the gate pays for one ride
/// instead of four. Recorded here because the **negative** controls are what attribute the win:
///
/// | law | changed against P152a | death | bomber phase armed | first live bomb |
/// | --- | --- | --- | --- | --- |
/// | V0 lowest | (P152a's own law) | 2,033 | never | never |
/// | V1 reachable-only | target choice only — skip what no angle reaches | 1,215 | never | never |
/// | V2 lead | crosshair only — [`lead_the_nearest_threat`] | **5,219** | **f4,637** | **f4,922** |
/// | V3 both | both of the above | 5,072 | **f4,637** | f4,838 |
///
/// V1 dying *earlier* than V0 says the win is not "aim more carefully": refusing an unreachable
/// para costs 818 frames. V2 and V3 arm on the **same frame** although their deaths differ by 147
/// frames — the arming frame belongs to the frame head's own counter, and the hand only decides
/// whether the life reaches it. It is the same frame 【P129a】's quiet bot bands measured (f4,637),
/// which is the point: the arming frame is not something this file can buy.
#[test]
#[ignore = "P153a probe"]
fn p153_probe_sharper_hand() {
    let dense = |v: TriggerView| v.gun_under_paddle_control;
    let run = |name: &str, law: fn(&HandView) -> Option<u8>| {
        let (ride, notes) = ride_with_laws(
            |view| match law(view) {
                Some(angle) => Command {
                    port: port_for_angle(angle),
                    aimed: Some(angle),
                },
                None => Command {
                    port: port_for_angle(view.sight.gun_angle()),
                    aimed: None,
                },
            },
            dense,
        );
        println!(
            "{name}: death {} boom {:?} para_kills {} flier_kills {} shots {} on_target {}/{} worst {}",
            ride.death.0,
            ride.boom.map(|b| b.frame),
            ride.para_kills.len(),
            ride.flier_kills.len(),
            ride.shots.len(),
            notes.on_target,
            notes.aimed,
            notes.worst_error
        );
        println!(
            "   wave {} mode {:#06x} bomber_phase {} budget {} bombs {} max_diff {} phase@{:?} (wave {:?} budget {:?}) bomb@{:?} score@{:?}",
            ride.max_wave, ride.max_mode_counter, ride.max_bomber_mode, ride.min_drop_budget,
            ride.max_bombs, ride.max_difficulty, ride.first_bomber_phase, ride.wave_at_phase,
            ride.drop_budget_at_phase, ride.first_bomb, ride.gains.first().map(|g| g.0)
        );
        println!("   boom_detail {:?}", ride.boom);
        println!("   arms {:?} death_scene {:?}", ride.arms, ride.death);
        println!(
            "   gains_last {:?}",
            &ride.gains[ride.gains.len().saturating_sub(3)..]
        );
    };
    // V0 baseline
    run("V0 lowest", aim_at_the_nearest_threat);
    // V1: skip a target no angle can reach (it has sunk below the muzzle line)
    fn v1(view: &HandView) -> Option<u8> {
        let muzzle = muzzle_at(view.sight.gun_angle())?;
        let mut all: Vec<sabotage_domain::SightedObject> = view.sight.paratroopers().to_vec();
        all.extend_from_slice(view.sight.aircraft());
        all.sort_by_key(|target| std::cmp::Reverse(target.row));
        all.into_iter().find_map(|target| {
            angle_aimed_at(
                muzzle,
                (column_centre_pixel(target.column), u16::from(target.row)),
            )
        })
    }
    // V3: both
    fn v3(view: &HandView) -> Option<u8> {
        let muzzle = muzzle_at(view.sight.gun_angle())?;
        let mut all: Vec<sabotage_domain::SightedObject> = view.sight.paratroopers().to_vec();
        all.extend_from_slice(view.sight.aircraft());
        all.sort_by_key(|target| std::cmp::Reverse(target.row));
        all.into_iter()
            .find_map(|target| led_angle(muzzle, target.column, target.row, target.row_change))
    }
    run("V1 reachable", v1);
    run("V2 lead", lead_the_nearest_threat);
    run("V3 both", v3);
}

/// 【P154a】the bomb-shooting law against P153a's, kept `#[ignore]` so the gate pays for one
/// ride instead of two. The two rides differ in **one** variable — which falling record the
/// hand points at first — and share [`led_angle`], the trigger rule, the seed, and the whole
/// per-frame contract.
///
/// What it prints, in order: how long the life was; whether the bomb ever came down on the gun
/// (`arms`, and the row each bomb was last seen at); whether a shell can retire a bomb record
/// before the floor (`bombs_shot_down`, which the detonation tail cannot write); and the two
/// numbers the ledger has never had from a player's own hands — the floor of the drop budget
/// and any difficulty above 0 (`$42E0`).
#[test]
#[ignore = "P154a probe"]
fn p154_probe_shoot_the_bombs() {
    let dense = |v: TriggerView| v.gun_under_paddle_control;
    let run = |name: &str, law: fn(&HandView) -> Option<u8>| {
        let (ride, notes) = ride_with_laws(
            |view| match law(view) {
                Some(angle) => Command {
                    port: port_for_angle(angle),
                    aimed: Some(angle),
                },
                None => Command {
                    port: port_for_angle(view.sight.gun_angle()),
                    aimed: None,
                },
            },
            dense,
        );
        println!(
            "{name}: death {} boundaries {} shots {} para_kills {} flier_kills {} score {} on_target {}/{} worst {}",
            ride.death.0,
            ride.boundaries,
            ride.shots.len(),
            ride.para_kills.len(),
            ride.flier_kills.len(),
            ride.max_score,
            notes.on_target,
            notes.aimed,
            notes.worst_error
        );
        println!(
            "   wave {} mode {:#06x} bomber_phase {} budget_min {} max_bombs {} max_diff {} phase@{:?} bomb@{:?}",
            ride.max_wave,
            ride.max_mode_counter,
            ride.max_bomber_mode,
            ride.min_drop_budget,
            ride.max_bombs,
            ride.max_difficulty,
            ride.first_bomber_phase,
            ride.first_bomb
        );
        println!(
            "   budget_zero@{:?} gains_count {}",
            ride.first_budget_zero,
            ride.gains.len()
        );
        for lift in &ride.difficulty_steps {
            println!("   lift {lift:?}");
        }
        for (frame, row, paid) in &ride.bombs_shot_down {
            println!(
                "   bomb_retired_above_floor f{frame} row {row} (contact floor {BOMB_CONTACT_FLOOR})                  paid {paid} para_kill_frame {} flier_kill_frame {}",
                ride.para_kills.contains(frame),
                ride.flier_kills.contains(frame)
            );
        }
        println!(
            "   bombs_shot_down {} {:?}\n   bombs_detonated {} {:?}\n   arms {:?}\n   gains_last {:?}\n   death_scene {:?}",
            ride.bombs_shot_down.len(),
            ride.bombs_shot_down,
            ride.bombs_detonated.len(),
            ride.bombs_detonated,
            ride.arms
                .iter()
                .map(|a| (a.frame, a.timer, a.bombs, a.side, a.walker_column))
                .collect::<Vec<_>>(),
            &ride.gains[ride.gains.len().saturating_sub(3)..],
            ride.death
        );
    };
    run("V2 lead (P153a)", lead_the_nearest_threat);
    run("V4 bombs-first", shoot_the_bombs_first);
}

/// 【P155a】the bomb-shooting law ridden on a **second** power-on RNG word, and the wave clock
/// does not move.
///
/// Until now this file had ridden exactly one value of the game's dice: `$42E4`/`$42E5`, the
/// word the frame body adds `$291B` to every frame (【P94b】), and the emulator's boot leaves
/// `$0000` there — so every ride from 【P147a】 to 【P154a】 is seed 0.
/// [`booted_machine_seeded`] and [`opening_from_press_seeded`] park a different word on both
/// sides at the one seam the machine parks it at, which turns "is the wave the dice or the
/// frame head's counter?" into a measurement instead of an argument.
///
/// ★Word `$0000` and word `$291B` arm the bomber phase on the **same frame**, f4,637 — the frame
/// 【P129a】 measured on a quiet board and 【P153a】 inferred from V2 and V3 arming on that frame
/// although their deaths were 147 frames apart. Now it holds across the seed axis, not just the
/// law axis: the phase comes from the frame head's own counter (【P132a】's `3 × 256 × 6` plus a
/// remainder) and no power-on word can move it.
///
/// ★What the word *does* own is the drop and everything downstream of it. The first live bomb
/// arrives on f4,922 in column `$0A` on word `$0000` and on **f5,111 in column `$09`** on word
/// `$291B` — 189 frames later, i.e. 【P154a】's "first bomb f4,922" was a seed-0 datum, not a
/// law, and this batch is what separates the two halves of that sentence. Downstream, on this
/// word the ride dies at the first detonation (f5,159 + the gun timer's 99 = **f5,258**) before
/// the wave can spend its budget, so the budget floors at 3 and `$42E0` never rises:
/// 【P154a】's difficulty lift needs the word as well as the law, and this is the honest
/// correction to make while that batch's numbers are still fresh.
///
/// The [`Ride`] harness contract is unchanged and applies to every boundary of this ride too:
/// [`diff_fields`] empty and the whole 8,192-byte page byte-identical to the board, with the
/// standing `awaits_key` difference alone on the death frame.
#[test]
fn a_second_power_on_word_moves_the_dice_not_the_wave_clock() {
    /// The word this ride parks: 【P94b】's per-frame step used as the power-on value, so the
    /// second case is a named quantity rather than an arbitrary bit pattern.
    const SEED: u16 = RNG_STEP;
    /// The arming frame, identical on every word the probe (`p155_probe_seed_axis`) rode —
    /// `$0000`, `$291B`, `$8ACE`, `$FFFF` — and identical to 【P129a】/【P153a】's quiet-board
    /// measurement. ★This is the reading this witness exists to hold.
    const FIRST_BOMBER_PHASE_FRAME: u32 = 4_637;
    /// The seeded half: when and where the first bomb arrives. Word `$0000` (the control, ridden
    /// live in 【P154a】's witness with these same two numbers pinned) vs. word `$291B`.
    const FIRST_BOMB_FRAME_SEED_ZERO: u32 = 4_922;
    const FIRST_BOMB_FRAME: u32 = 5_111;
    const FIRST_BOMB_COLUMN: u8 = 0x09;
    const FIRST_BOMB_COLUMN_SEED_ZERO: u8 = 0x0a;
    /// The death the word buys instead: one detonation, then the gun timer, 【P151a】's rule
    /// re-witnessed on a word nobody has ridden before.
    const DETONATION_FRAME: u32 = 5_159;
    const DETONATION_ROW: u8 = 156;
    const GUN_TIMER_FRAMES: u32 = 99;
    const DEATH_FRAME: u32 = DETONATION_FRAME + GUN_TIMER_FRAMES;
    const BOUNDARIES: usize = 5_259;
    /// The death scene: `$42DF`,`$42E1`,`$42EA`,`$42DE`,`$42DB`. The barrel sits at `$12` here
    /// where 【P154a】's word left it at `$10` — the shape of the scene is the same, the angle it
    /// is pinned at is the word's.
    const SCENE: (u8, u8, u8, u8, [u8; 2]) = (1, 0x12, 0x12, 1, [0x34, 0x12]);
    /// The wave spends at most one drop per detonation and this word's life ends after one, so
    /// the budget this ride leaves unspent is the ledger's evidence that the lift was not owed
    /// to the law alone.
    const BUDGET_FLOOR: u8 = 3;
    /// Two numbers quoted to show the ride is the *same* ride and not a shorter game: the
    /// trigger cadence 【P150a】 measured as the board's ceiling, and the score's peak.
    const SHELLS_FIRED: usize = 965;
    const MAX_SCORE: u16 = 14;

    let dense = |v: TriggerView| v.gun_under_paddle_control;
    let (ride, _) = ride_with_laws_seeded(
        SEED,
        |view| match shoot_the_bombs_first(view) {
            Some(angle) => Command {
                port: port_for_angle(angle),
                aimed: Some(angle),
            },
            None => Command {
                port: port_for_angle(view.sight.gun_angle()),
                aimed: None,
            },
        },
        dense,
    );

    // ★读数一（本台账的主轴）：波次时钟不随骰子走。
    assert_eq!(
        ride.first_bomber_phase,
        Some(FIRST_BOMBER_PHASE_FRAME),
        "the bomber phase moved off f{FIRST_BOMBER_PHASE_FRAME} when the power-on word changed: \
         $42DA first came alive at {:?}, so the wave clock is not the frame head's counter after \
         all",
        ride.first_bomber_phase
    );

    // ★读数二（被骰子搬走的那一半）：第一枚活炸弹的帧与列都换了主人。
    assert_eq!(
        (ride.first_bomb, ride.first_bomb_column),
        (Some(FIRST_BOMB_FRAME), Some(FIRST_BOMB_COLUMN)),
        "the drop is no longer where this word put it (word $0000 put it at \
         f{FIRST_BOMB_FRAME_SEED_ZERO} column {FIRST_BOMB_COLUMN_SEED_ZERO:#04x}): got \
         {:?} column {:?}",
        ride.first_bomb,
        ride.first_bomb_column
    );
    assert_ne!(
        ride.first_bomb,
        Some(FIRST_BOMB_FRAME_SEED_ZERO),
        "the second word produced the seed-0 drop frame, so the seed axis is vacuous and the \
         dice are doing nothing"
    );

    // ★读数三：这条命在第一枚引爆后就被枪的计时表带走，波次来不及花完预算。
    assert_eq!(
        ride.bombs_detonated,
        vec![(DETONATION_FRAME, DETONATION_ROW)],
        "the detonation tail retired a different set of records: {:?}",
        ride.bombs_detonated
    );
    assert_eq!(
        ride.arms.len(),
        1,
        "the gun-destroy timer was armed a different number of times: {:?}",
        ride.arms
            .iter()
            .map(|a| (a.frame, a.timer))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        (ride.death.0, ride.death.1),
        (DEATH_FRAME, SCENE),
        "the life no longer ends at the detonation plus the gun timer"
    );
    assert_eq!(
        ride.death.0,
        DETONATION_FRAME + GUN_TIMER_FRAMES,
        "【P151a】's death rule (last detonation + {GUN_TIMER_FRAMES}) no longer holds on this word"
    );
    assert_eq!(
        ride.boundaries, BOUNDARIES,
        "the ride is no longer the death frame plus the death boundary"
    );

    // 预算与难度：这条命的地板是 3，$42E0 一动不动 —— P154a 的那一步不是律独自买到的。
    assert_eq!(
        ride.min_drop_budget, BUDGET_FLOOR,
        "$42DB no longer floors at {BUDGET_FLOOR} on this word: the wave got as far as {:?}",
        ride.first_budget_zero
    );
    assert!(
        ride.first_budget_zero.is_none(),
        "the drop budget bottomed out on a word that was never going to reach it: f{:?}",
        ride.first_budget_zero
    );
    assert!(
        ride.difficulty_steps.is_empty(),
        "$42E0 rose on a ride whose wave never spent its budget: {:?}",
        ride.difficulty_steps
    );
    assert_eq!(
        ride.max_difficulty, 0,
        "the difficulty is no longer flat on this word"
    );

    // 同一条 ride，不是一局更短的游戏：板自己的射击天花板与分数峰值。
    assert_eq!(
        ride.shots.len(),
        SHELLS_FIRED,
        "the board fired a different number of shells, so this is not the same ride"
    );
    assert_eq!(
        ride.max_score, MAX_SCORE,
        "the score peak moved with the word"
    );
    assert_eq!(
        ride.max_bombs, 1,
        "the same screen ever carried {} live bombs, where every word so far held one",
        ride.max_bombs
    );
}

/// 【P155a】the bomb-shooting law ridden on several power-on RNG words, kept `#[ignore]` so
/// the gate pays for one ride instead of four.
///
/// The word at `$42E4`/`$42E5` is the game's only dice, and until now this file had ridden
/// exactly one value of it: the emulator's boot leaves `$0000`, so 【P147a】 through 【P154a】
/// are all seed 0. [`booted_machine_seeded`] and [`opening_from_press_seeded`] park a
/// different word on both sides at the one seam the machine parks it at, which turns the
/// question into a measurement:
///
/// * **what the seed cannot move** — if the wave clock is the frame head's own counter, as
///   【P153a】 argued from V2 and V3 arming on the same frame 147 frames apart in death, then
///   the bomber phase, the first live bomb, the boundary the drop budget reads 0 and the
///   boundary `$42E0` rises must all sit on the same frames for every word. Those four frames
///   are arithmetic (`3 × 256 × 6` plus a remainder, 【P132a】/【P153a】), not dice.
/// * **what the seed does move** — where the bomb arrives (column) and therefore how the life
///   plays out to its death frame. If a second word changed nothing at all the seed axis would
///   be vacuous and the "one seed" caveat would still be owed.
#[test]
#[ignore = "P155a probe"]
fn p155_probe_seed_axis() {
    let dense = |v: TriggerView| v.gun_under_paddle_control;
    for seed in [0u16, RNG_STEP, 0x8ace, 0xffff] {
        let (ride, notes) = ride_with_laws_seeded(
            seed,
            |view| match shoot_the_bombs_first(view) {
                Some(angle) => Command {
                    port: port_for_angle(angle),
                    aimed: Some(angle),
                },
                None => Command {
                    port: port_for_angle(view.sight.gun_angle()),
                    aimed: None,
                },
            },
            dense,
        );
        let (scene_sel, scene_desired, scene_current, scene_num, scene_prev) = ride.death.1;
        println!(
            "seed {seed:#06x}: death {} boundaries {} phase@{:?} bomb@{:?} col {:#04x} \
             budget_zero@{:?} lifts {:?} budget_min {} max_bombs {} score {} \
             para {} flier {} shots {} on_target {}/{} worst {}
             scene {:#04x} {:#04x} {:#04x} {:#04x} [{:#04x},{:#04x}]",
            ride.death.0,
            ride.boundaries,
            ride.first_bomber_phase,
            ride.first_bomb,
            ride.first_bomb_column.unwrap_or(0),
            ride.first_budget_zero,
            ride.difficulty_steps
                .iter()
                .map(|l| (l.frame, l.difficulty, l.para_threshold, l.flier_threshold))
                .collect::<Vec<_>>(),
            ride.min_drop_budget,
            ride.max_bombs,
            ride.max_score,
            ride.para_kills.len(),
            ride.flier_kills.len(),
            ride.shots.len(),
            notes.on_target,
            notes.aimed,
            notes.worst_error,
            scene_sel,
            scene_desired,
            scene_current,
            scene_num,
            scene_prev[0],
            scene_prev[1]
        );
        println!(
            "    bombs_detonated {:?} arms {:?} shot_down {:?} gains_last {:?}",
            ride.bombs_detonated,
            ride.arms
                .iter()
                .map(|a| (a.frame, a.timer, a.bombs, a.frags_at, a.side))
                .collect::<Vec<_>>(),
            ride.bombs_shot_down,
            &ride.gains[ride.gains.len().saturating_sub(3)..]
        );
    }
}

/// 【P156a】the P147a ride **parked at a boundary**: the same seeded ride, the same two laws,
/// the same per-frame contract, stopped at the boundary *before* frame `stop_frame`, handing
/// the board and the domain back so one witness can run that single frame itself.
///
/// A deliberate fork of [`ride_with_laws_seeded`] rather than a flag on it: that ride's job is
/// to count a whole life, and a witness that wants the machine mid-life would have to drag a
/// `Ride` through it. Fidelity is not assumed — the frame the caller runs afterwards is checked
/// against the domain's own `tick` on the same [`sabotage_domain::machine_shape::GunInput`], under the standing
/// contract (`diff_fields` empty, the whole 8,192-byte page byte-identical), so a fork that
/// drifted would fail there rather than silently measure a different frame.
///
/// Returns the board, the domain, the port plan and the press the laws chose for `stop_frame`,
/// the input the ride would have fed it, and the frame number it parked on.
pub(crate) fn p156_ride_to_boundary(
    rng_seed: u16,
    stop_frame: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> (
    SemanticMachine,
    Game,
    Command,
    bool,
    sabotage_domain::machine_shape::GunInput,
    u32,
) {
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };

    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());

    let mut game = Option::<Game>::None;
    let mut view = TriggerView {
        gun_under_paddle_control: false,
        shells_in_flight: 0,
    };
    let mut hand_view = HandView {
        frame: 0,
        sight: sabotage_domain::Sighting::new(GUN_ANGLE_AT_FIRST_BOUNDARY),
    };
    let mut frame = 0u32;
    loop {
        let pressed = rule(view);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let command = hand(&hand_view);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(port_for(num_before, command.port));
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            paddle_buttons: [pressed, pressed],
            ..quiet_input()
        };
        if frame == stop_frame {
            let game = game
                .take()
                .expect("the opening frame is long past by any boundary this is asked for");
            return (m, game, command, pressed, input, frame);
        }
        let pc = ride_life_frame_fused(&mut m, command.port);
        assert_ne!(
            pc, KEYLOOP,
            "the ride died at frame {frame}, before the frame asked for"
        );
        let game = game.get_or_insert_with(|| {
            opening_from_press_seeded(
                rng_seed,
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the parked ride steered the board differently: {diffs:?}",
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        let census = board.shells.iter().filter(|s| s.active != 0).count();
        view = TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: census,
        };
        hand_view = HandView {
            frame: frame + 1,
            sight: board.boundary_sighting(),
        };
        frame += 1;
    }
}

/// One record byte that moved during 【P156a】's traced frame: which `pc`'s store moved it,
/// which record field it landed on, and the byte before and after.
pub(crate) struct P156Write {
    pub(crate) pc: u16,
    pub(crate) at: crate::domain_export::RecordField,
    pub(crate) old: u8,
    pub(crate) new: u8,
}

impl P156Write {
    /// The log form: `pc 0x6010 bomb[1].status 0x03->0x00`.
    pub(crate) fn describe(&self) -> String {
        format!(
            "pc {:#06x} {} {:#04x}->{:#04x}",
            self.pc, self.at, self.old, self.new
        )
    }
}

/// What 【P156a】's trace of one frame saw: every record write in the order it happened, plus
/// the boundary readings on either side of it so a witness can say what the writes mean.
pub(crate) struct P156Frame {
    /// every byte of the two watched record blocks that moved, in order
    pub(crate) writes: Vec<P156Write>,
    /// instructions the machine took to finish the frame
    pub(crate) steps: u64,
    /// where the frame ended — [`MAIN`], which [`p156_trace_frame`] asserts
    pub(crate) end_pc: u16,
    /// live bombs at the boundary before the frame: `(slot, y, x_hi, old_y)`
    pub(crate) bombs_before: Vec<(usize, u8, u8, u8)>,
    /// live shells at the boundary before the frame: `(slot, x_whole, y_whole)`
    pub(crate) shells_before: Vec<(usize, i16, i16)>,
    /// the same two censuses after the frame, taken from the domain's side
    pub(crate) bombs_after: Vec<(usize, u8, u8, u8)>,
    pub(crate) shells_after: Vec<(usize, i16, i16)>,
    /// every bomb record's `(status, old_status)` on either side of the frame, **dead records
    /// included**: 【P158a】 is about a record that is already dead and still on the page, which
    /// a live-only census cannot even see.
    pub(crate) bomb_status_before: Vec<(usize, u8, u8)>,
    pub(crate) bomb_status_after: Vec<(usize, u8, u8)>,
    /// the score on either side of the frame, from the domain's own state
    pub(crate) score_before: u16,
    pub(crate) score_after: u16,
    /// what the laws handed the frame: the trigger, the port, whether the gun was aimed, and
    /// the paddle count the ride fed the domain
    pub(crate) pressed: bool,
    pub(crate) port: f64,
    pub(crate) aimed: Option<u8>,
    pub(crate) paddle_count: u8,
}

impl P156Frame {
    /// The writes that landed on one record block (`"bomb"` or `"shell"`).
    pub(crate) fn writes_to(&self, record: &str) -> Vec<&P156Write> {
        self.writes
            .iter()
            .filter(|w| w.at.record == record)
            .collect()
    }

    /// Failure-message form of a set of writes.
    pub(crate) fn show(&self, writes: &[&P156Write]) -> String {
        writes
            .iter()
            .map(|w| w.describe())
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// Live bomb records, as the boundary wants to report them.
fn p156_live_bombs(game: &Game) -> Vec<(usize, u8, u8, u8)> {
    game.snapshot()
        .bombs
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_active())
        .map(|(slot, b)| (slot, b.y, b.x_hi, b.old_y))
        .collect()
}

/// Live shell records. `whole()` is signed on purpose: a shell parked off the left edge reads
/// negative, and printing it as a byte would hide that.
fn p156_live_shells(game: &Game) -> Vec<(usize, i16, i16)> {
    game.snapshot()
        .shells
        .iter()
        .enumerate()
        .filter(|(_, s)| s.active != 0)
        .map(|(slot, s)| (slot, s.x.whole(), s.y.whole()))
        .collect()
}

/// Every byte a traced frame is watched on: the two record blocks plus the gun-destroy timer
/// ( [`crate::domain_export::GUN_TIMER_RANGE`]). One function so the witness and any later trace
/// agree on what "watched" means, and so a byte outside it cannot quietly be forgotten.
fn p156_watched_bytes(ram: &[u8]) -> Vec<(usize, u8)> {
    crate::domain_export::SHELL_RANGE
        .clone()
        .chain(crate::domain_export::BOMB_RANGE.clone())
        .chain(crate::domain_export::GUN_TIMER_RANGE.clone())
        .map(|addr| (addr, ram[addr]))
        .collect()
}

/// Both status bytes of every bomb record, live or not.
fn p156_bomb_status_pair(game: &Game) -> Vec<(usize, u8, u8)> {
    game.snapshot()
        .bombs
        .iter()
        .enumerate()
        .map(|(slot, b)| (slot, b.status, b.old_status))
        .collect()
}

/// 【P156a】run the frame that retires a bomb record **above** the contact floor one step at a
/// time, and ask which `pc` wrote the byte.
///
/// 【P154a】/【P155a】 both left the same sentence in their "not proven": a live bomb record
/// stops being live at a row the detonation tail is not even allowed to read (`<
/// [`BOMB_CONTACT_FLOOR`]`), the same frame the score rises, and the frame is in neither the
/// para nor the flier kill list — so the shell was blamed **by elimination**. Elimination is not
/// a witness. This traces the frame instead of inferring it: it parks the ride at the boundary
/// before `stop_frame`, runs that one frame with the fused layer off
/// ([`SemanticMachine::defuse_routines`]) so the stores are attributed to real per-instruction
/// addresses rather than to a routine entry, and compares the two record blocks
/// ([`crate::domain_export::SHELL_RANGE`], [`crate::domain_export::BOMB_RANGE`]) around every
/// step.
///
/// Three things it has to establish before the log means anything, and all three are asserted
/// here rather than assumed, so no caller can trust an unvalidated trace:
///
/// * the frame ended where a frame ends — [`MAIN`], not `KEYLOOP` and not a mid-frame exit, so
///   the writes below are a whole frame's worth and not half of one;
/// * the frame it traced **is** the ride's frame — afterwards the domain's own `tick` on the
///   same input still leaves `diff_fields` empty and the whole page byte-identical, so taking
///   the fused layer off mid-life preserves the frame (this is also the ledger's first witness
///   that defusing is a mid-ride switch, not a boot-time one);
/// * the record block was read through the projection that owns it
///   ([`crate::domain_export::record_field`]), so the log names record fields and the witness
///   can assert on them instead of re-deriving an address.
fn p156_trace_frame(
    rng_seed: u16,
    stop_frame: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> P156Frame {
    p156_trace_frame_watched(
        rng_seed,
        stop_frame,
        hand,
        rule,
        p156_watched_bytes,
        &mut |_, _, _| {},
    )
}

/// 【P159a】the same trace with the watch set handed in. 【P156a】/【P157a】/【P158a】 ask "which
/// `pc` moved a **record** byte"; 【P159a】 asks a question that lives one store earlier — whether
/// the draw pass ever ran its kill branch at all — and that question is not answerable from the
/// record block, because the branch's first act is on two zero-page bytes. Rather than widen
/// `p156_watched_bytes` and silently change what the three existing witnesses assert about, the
/// watch set becomes a parameter and each batch names its own.
fn p156_trace_frame_watched(
    rng_seed: u16,
    stop_frame: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
    watch_bytes: impl Fn(&[u8]) -> Vec<(usize, u8)>,
    // 【P160a】`tap` runs before every step with the machine, the `pc` that step is about to run,
    // and the step index. A byte watch can only report a byte that **moved**; "what did the scan
    // compare, and which of its tests sent it away?" is a question about values that did *not*
    // change, so the trace needs a tap as well as a watch.
    tap: &mut dyn FnMut(&SemanticMachine, u16, u64),
) -> P156Frame {
    let (m, game, command, pressed, input, frame) =
        p156_ride_to_boundary(rng_seed, stop_frame, hand, rule);
    assert_eq!(frame, stop_frame);
    let (frame, _machine, _game) =
        p156_trace_from(m, game, command, pressed, input, watch_bytes, tap);
    frame
}

/// 【P210a】the trace half of [`p156_trace_frame_watched`], split out so a witness can park its
/// own ride, **poke the board** at the boundary, rebuild the domain from the poked snapshot,
/// and only then hand the frame over — which is what 【P210a】's ride is: the frame itself stays
/// real (board-driven, [`MAIN`] to [`MAIN`], the whole page byte-equal against the rebuilt
/// domain); only the boundary is constructed.
///
/// The contract is identical to the composed function's, and it runs on whatever `game` the
/// caller hands in: the frame is stepped defused with every watched record byte logged against
/// its storing `pc`, and afterwards the domain's own `tick` on the same input must still leave
/// `diff_fields` empty and the page byte-identical. A rebuilt game that does not honour the
/// poke therefore reddens here, not silently downstream. The board and the ticked domain come
/// back out so a witness can ride on past the constructed frame — 【P210a】 needs the two
/// frames after the kill to see the erase debt paid.
pub(crate) fn p156_trace_from(
    mut m: SemanticMachine,
    mut game: Game,
    command: Command,
    pressed: bool,
    input: sabotage_domain::machine_shape::GunInput,
    watch_bytes: impl Fn(&[u8]) -> Vec<(usize, u8)>,
    tap: &mut dyn FnMut(&SemanticMachine, u16, u64),
) -> (P156Frame, SemanticMachine, Game) {
    assert_eq!(
        m.cpu.pc, MAIN,
        "the parked ride is not sitting on the frame head"
    );

    let bombs_before = p156_live_bombs(&game);
    let shells_before = p156_live_shells(&game);
    let p156_bomb_status_pair_before = p156_bomb_status_pair(&game);
    let score_before = game.snapshot().score.value();

    let watch = |m: &SemanticMachine| -> Vec<(usize, u8)> {
        let ram = m.ram();
        watch_bytes(ram)
    };
    m.set_paddle(0, 0.0);
    m.set_paddle(1, command.port);
    let defused_before = m.defuse_routines(true);
    assert!(
        !defused_before,
        "the ride parks with the fused layer on, i.e. `defused` false"
    );
    let mut previous = watch(&m);
    let mut writes: Vec<P156Write> = Vec::new();
    let mut steps = 0u64;
    let end_pc = loop {
        let pc = m.cpu.pc;
        tap(&m, pc, steps);
        m.step();
        steps += 1;
        let now = watch(&m);
        for ((addr, was), (_, is)) in previous.iter().zip(now.iter()) {
            if was != is {
                if let Some(at) = crate::domain_export::record_field(*addr) {
                    writes.push(P156Write {
                        pc,
                        at,
                        old: *was,
                        new: *is,
                    });
                }
            }
        }
        previous = now;
        let pc = m.cpu.pc;
        assert!(steps < 2_000_000, "no frame boundary after {steps} steps");
        if pc == MAIN || pc == KEYLOOP {
            break pc;
        }
    };
    m.defuse_routines(defused_before);
    assert_eq!(
        end_pc, MAIN,
        "the trace ended at {end_pc:#06x} rather than on the frame head after {steps} steps: \
         what was logged is not one whole frame"
    );

    game.tick(input.paddle_count, input.paddle_buttons);
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "the defused frame is not the domain's frame: {diffs:?}"
    );
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "the defused frame's page is not the domain's"
    );

    (
        P156Frame {
            writes,
            steps,
            end_pc,
            bombs_before,
            shells_before,
            bombs_after: p156_live_bombs(&game),
            shells_after: p156_live_shells(&game),
            bomb_status_before: p156_bomb_status_pair_before,
            bomb_status_after: p156_bomb_status_pair(&game),
            score_before,
            score_after: game.snapshot().score.value(),
            pressed,
            port: command.port,
            aimed: command.aimed,
            paddle_count: input.paddle_count,
        },
        m,
        game,
    )
}

/// 【P156a】print the trace: the boundary, every record byte that moved, and the next boundary.
///
/// Kept alongside [`p156_the_shell_clash_tail_is_who_clears_the_bomb_record`] rather than
/// replaced by it, for the standing reason: the witness pins the reading, the probe shows the
/// frame it came from.
#[test]
#[ignore = "P156a probe"]
fn p156_probe_who_clears_the_bomb_record() {
    /// The retirement 【P154a】/【P155a】 both attributed to the shell by elimination: word
    /// `$0000`, bomb-first law, last row seen **137** — eighteen rows above the floor.
    const RETIREMENT_FRAME: u32 = 4_966;

    let trace = p156_trace_frame(
        0,
        RETIREMENT_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    println!(
        "boundary f{RETIREMENT_FRAME}: pressed {} port {} aimed {:?} paddle_count {}",
        trace.pressed, trace.port, trace.aimed, trace.paddle_count
    );
    println!(
        "   live bombs (slot, y, x_hi, old_y) {:?}",
        trace.bombs_before
    );
    println!(
        "   live shells (slot, x_whole, y_whole) {:?}",
        trace.shells_before
    );
    println!(
        "   frame traced: {} steps, ends at {:#06x}",
        trace.steps, trace.end_pc
    );
    println!("   --- every record byte that moved this frame ---");
    for write in &trace.writes {
        println!("   {}", write.describe());
    }
    println!("   --- bomb writes only ---");
    for write in trace.writes_to("bomb") {
        println!("   {}", write.describe());
    }
    println!(
        "   score {} -> {} across the frame",
        trace.score_before, trace.score_after
    );
    println!(
        "   next boundary: live bombs {:?}, live shells {:?} (the defused frame agreed with the \
         domain on every field and all 8,192 page bytes)",
        trace.bombs_after, trace.shells_after
    );
}

/// The bomb-first hand of 【P154a】/【P155a】, spelled once so the probe and its witness aim the
/// same gun at the same frame.
pub(crate) fn p156_bombs_first_hand(view: &HandView) -> Command {
    match shoot_the_bombs_first(view) {
        Some(angle) => Command {
            port: port_for_angle(angle),
            aimed: Some(angle),
        },
        None => Command {
            port: port_for_angle(view.sight.gun_angle()),
            aimed: None,
        },
    }
}

/// The dense trigger of 【P150a】 onward: fire whenever the gun is under paddle control.
pub(crate) fn p156_dense_trigger(view: TriggerView) -> bool {
    view.gun_under_paddle_control
}

/// 【P156a】the silent witness: the frame that retires a bomb record eighteen rows above the
/// contact floor is written by the shell's clash tail, and by nothing else.
///
/// This closes the sentence 【P154a】 and 【P155a】 both had to leave open. Both watched a live
/// bomb record stop being live at a row the detonation tail cannot read (`<
/// [`BOMB_CONTACT_FLOOR`]`), on the same frame the score rose, in a frame belonging to neither
/// the para nor the flier kill list — and blamed the shell **by elimination**. Elimination only
/// rules out the suspects the ledger had already named. [`p156_trace_frame`] reads the frame
/// instead, and the frame says the same thing with the suspect's name on it: exactly one store
/// touches any bomb `status` byte all frame, it comes from the clash tail of `test_bomb_shot`
/// ([`BOMB_CLASH_STATUS_STORE`]), and it clears the slot that was live at the boundary.
///
/// Three adjacent readings come free with the trace and are pinned here because they are the
/// halves and the order of one store that a reader most easily conflates:
///
/// * the shell that landed the hit retires itself at [`BOMB_SHELL_DISABLE_STORE`] in the same
///   frame — the hit costs the player a shell, which is why the shell census on the next
///   boundary is one short;
/// * `old_status` is **not** written by the tail: it is mirrored from `status` later in the same
///   frame by [`BOMB_OLD_STATUS_MIRROR`], and the mirror lands *after* the clash, so this record
///   loses both bytes together. That is the order the shell leg gives: `updates.rs` says of a
///   kill inside the bomb draw that "`old_status` keeps the pre-kill status, because the copy
///   happens before the draw" — true of that path, and the other order is what a shell-leg kill
///   pays, which is why the next frame's erase pass skips the record instead of drawing a ghost;
/// * with the mirror last, the frame's two bomb writes are the whole story: the record was
///   erased at its old row (the erase pass reads `old_status`, still live when it ran) and never
///   redrawn (`BEQ` after the mirror), which is exactly what the byte-identical page requires.
///
/// [`sabotage_domain`] states the first two halves at `updates.rs` "bomb (`$600E-$6010`):
/// `status <- 0` — `old_status` stays"; this is the first time the machine has been made to
/// agree on the pc doing it and on which order the frame paid.
///
/// What is **not** proven: only this one word, this one law, this one retirement; the hit test's
/// own geometry (it reads `old_x_hi`/`old_y` while the burst reads live geometry) is
/// 【P154a】's evidence and was not re-measured here; the identity of the frame-tail mirror is
/// the disassembly's, cited below, not re-derived; the page-diff residual is unchanged; and the
/// law still lives in the test, not the domain.
#[test]
fn p156_the_shell_clash_tail_is_who_clears_the_bomb_record() {
    /// The retirement 【P154a】/【P155a】 both attributed to the shell by elimination: word
    /// `$0000`, bomb-first law, seed 0, last row seen **137** — eighteen rows above the floor.
    const RETIREMENT_FRAME: u32 = 4_966;
    const LAST_ROW_SEEN: u8 = 137;
    /// The slot 【P154a】 reported, and the geometry the boundary reads for it.
    const BOMB_SLOT: usize = 1;
    const BOMB_AT_HIT: (u8, u8, u8) = (LAST_ROW_SEEN, 20, 132);
    /// The shell that lands the hit: live at the boundary, retired by the same frame.
    const SHELL_SLOT: usize = 4;
    /// `$6010` — `STA $6B51,X` at `TestBombShot_Clash`, with `A = 0` from the `LDA #$00` at
    /// `$600E` and `X` still the bomb slot the loop is testing (`DISASSEMBLY.md:3588-3592`).
    /// The only store in the routine that clears a bomb record; what follows it, `JSR $6B1D`,
    /// is the burst and sound tail 【P147a】's shell-chain witnesses already pin.
    const BOMB_CLASH_STATUS_STORE: u16 = 0x6010;
    /// `$5FBF` — `STA $42F5,Y` at `UpdateShells_DisableShell`, the shell loop's own retirement
    /// of the current record (`DISASSEMBLY.md:3537-3540`).
    const BOMB_SHELL_DISABLE_STORE: u16 = 0x5FBF;
    /// `$69FC` — `STA $6B49,X` at `UpdateBombs_SkipErase`: after the erase pass has run (or
    /// been skipped) the bomb loop copies `status` into `old_status` before deciding whether to
    /// move and redraw the record (`DISASSEMBLY.md:4449-4453`).
    const BOMB_OLD_STATUS_MIRROR: u16 = 0x69FC;
    /// A live bomb record reads non-zero, and the sign bit picks the side
    /// ([`sabotage_domain::Bomb::is_left`] and its mirror); `3` is the falling record the boundary
    /// reported.
    const LIVE_BOMB_STATUS: u8 = 0x03;
    const RETIRED: u8 = 0x00;
    const LIVE_SHELL: u8 = 0x01;
    /// The clash tail's award: the `+$19` 【P147a】 pins for
    /// [`sabotage_domain::ShellTailKind::Bomb`], paid through `increase_score_with_screen` and
    /// read back here as BCD digits, so 19. Pinned as a reading rather than as this batch's
    /// claim — it is what turns 【P154a】's "the score rises the same frame" into a number.
    const SCORE_AWARD: u16 = 19;

    let trace = p156_trace_frame(
        0,
        RETIREMENT_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );

    // 边界读数：全场只一枚活炸弹，行 137 —— 正是 P154a/P155a 报的那一枚。
    assert_eq!(
        trace.bombs_before,
        vec![(BOMB_SLOT, BOMB_AT_HIT.0, BOMB_AT_HIT.1, BOMB_AT_HIT.2)],
        "the frame that was traced is not the retirement frame P154a reported: the boundary held \
         these live bombs"
    );
    assert!(
        trace.bombs_before[0].1 < BOMB_CONTACT_FLOOR,
        "row {} is no longer above the contact floor, so this frame is back in the detonation \
         tail's reach and the elimination it was meant to close is not the one being closed",
        trace.bombs_before[0].1
    );

    // ★主读数：整帧只有这一笔写任何一枚 bomb 的 status。
    let bomb_writes = trace.writes_to("bomb");
    let status_writes: Vec<&P156Write> = bomb_writes
        .iter()
        .copied()
        .filter(|w| w.at.field == "status")
        .collect();
    assert_eq!(
        status_writes.len(),
        1,
        "more than one store cleared a bomb record this frame, so the retirement is not a \
         single witness: {}",
        trace.show(&status_writes)
    );
    let hit = status_writes[0];
    assert_eq!(
        hit.pc,
        BOMB_CLASH_STATUS_STORE,
        "the store that retired the bomb did not come from the shell's clash tail: {}",
        hit.describe()
    );
    assert_eq!(
        (hit.at.slot, hit.old, hit.new),
        (BOMB_SLOT, LIVE_BOMB_STATUS, RETIRED),
        "the clash tail cleared a different record than the one that was live at the boundary: \
         {}",
        hit.describe()
    );

    // 同一帧，那枚弹壳自己退役：$5FBF，写的是命中它的那一发。
    let shell_retires: Vec<&P156Write> = trace
        .writes_to("shell")
        .iter()
        .copied()
        .filter(|w| w.at.field == "active")
        .collect();
    assert_eq!(
        shell_retires.len(),
        1,
        "the frame retired {} shell records, not the one that landed the hit: {}",
        shell_retires.len(),
        trace.show(&shell_retires)
    );
    let retired_shell = shell_retires[0];
    assert_eq!(
        (retired_shell.pc, retired_shell.at.slot),
        (BOMB_SHELL_DISABLE_STORE, SHELL_SLOT),
        "the shell that retired was not the shell loop disabling its current record: {}",
        retired_shell.describe()
    );
    assert_eq!(
        (retired_shell.old, retired_shell.new),
        (LIVE_SHELL, RETIRED),
        "the shell did not go from live to retired: {}",
        retired_shell.describe()
    );
    assert!(
        trace
            .shells_before
            .iter()
            .any(|(slot, _, _)| *slot == SHELL_SLOT),
        "shell {SHELL_SLOT} was not even live at the boundary, so it cannot have landed the hit: \
         {:?}",
        trace.shells_before
    );

    // `old_status` 不是命中尾写的：帧尾镜像，且发生在命中之后。
    let old_status: Vec<&P156Write> = bomb_writes
        .iter()
        .copied()
        .filter(|w| w.at.field == "old_status")
        .collect();
    assert_eq!(
        old_status.len(),
        1,
        "expected exactly one `old_status` write, from the frame-tail mirror: {}",
        trace.show(&old_status)
    );
    assert_eq!(
        (
            old_status[0].pc,
            old_status[0].at.slot,
            old_status[0].old,
            old_status[0].new
        ),
        (BOMB_OLD_STATUS_MIRROR, BOMB_SLOT, LIVE_BOMB_STATUS, RETIRED),
        "the frame-tail mirror is not what moved `old_status`: {}",
        old_status[0].describe()
    );
    let bomb_field_order = |field: &str| {
        trace
            .writes
            .iter()
            .position(|w| w.at.record == "bomb" && w.at.field == field)
    };
    let hit_order = bomb_field_order("status").expect("the clash write is in the log");
    let mirror_order = bomb_field_order("old_status").expect("the mirror write is in the log");
    assert!(
        hit_order < mirror_order,
        "`old_status` was mirrored before the clash cleared `status`, so the erase pass would \
         still have drawn the bomb this frame"
    );

    // 整帧对 bomb 记录的写就这两笔：别的字段（几何、速度档）一笔都没有 —— 命中之后这枚炸弹
    // 既不擦也不画也不下落。
    assert_eq!(
        bomb_writes.len(),
        2,
        "the bomb records took {} writes this frame, not the clash store plus the frame-tail \
         mirror: {}",
        bomb_writes.len(),
        trace.show(&bomb_writes)
    );

    // 下一边界：记录确实没了，弹壳也没了，分数在同一帧上涨。
    assert!(
        trace.bombs_after.is_empty(),
        "the record survived the frame the clash tail cleared it: {:?}",
        trace.bombs_after
    );
    assert!(
        !trace
            .shells_after
            .iter()
            .any(|(slot, _, _)| *slot == SHELL_SLOT),
        "shell {SHELL_SLOT} came back live at the next boundary: {:?}",
        trace.shells_after
    );
    // P154a 那句"分数在同一帧上涨"在这里有了数额：命中尾的那一笔 +$19。
    assert_eq!(
        trace.score_after - trace.score_before,
        SCORE_AWARD,
        "the retirement frame did not pay the clash tail's award: the domain read {} -> {}",
        trace.score_before,
        trace.score_after
    );
}

/// 【P157a】the other way a bomb record stops being live: it reaches the gun. Same machinery as
/// [`p156_trace_frame`], the other side of the row gate.
///
/// 【P151a】 established what the arming means for the player — the ride dies on the arming frame
/// plus the countdown — and 【P153a】 that the machine, not the saboteur, loaded `$42E8` in this
/// law's life. Both readings come from the domain's own model. This reads the frame: which `pc`
/// retires the record, which `pc` arms the timer, and what the frame's late entry then does to
/// that byte before the next boundary.
#[test]
#[ignore = "P157a probe"]
fn p157_probe_who_detonates_the_bomb() {
    /// The first detonation of 【P154a】's bomb-first ride at word `$0000`/seed 0: row **156**,
    /// one row past the contact floor, and the ride's `arms` reading puts the boundary byte at
    /// 99.
    const DETONATION_FRAME: u32 = 5_054;

    let trace = p156_trace_frame(
        0,
        DETONATION_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    println!(
        "boundary f{DETONATION_FRAME}: pressed {} port {} aimed {:?} paddle_count {}",
        trace.pressed, trace.port, trace.aimed, trace.paddle_count
    );
    println!(
        "   live bombs (slot, y, x_hi, old_y) {:?}",
        trace.bombs_before
    );
    println!(
        "   frame traced: {} steps, ends at {:#06x}",
        trace.steps, trace.end_pc
    );
    println!("   --- every watched byte that moved this frame ---");
    for write in &trace.writes {
        println!("   {}", write.describe());
    }
    println!("   --- bomb and gun writes only ---");
    for write in trace
        .writes_to("bomb")
        .into_iter()
        .chain(trace.writes_to("gun"))
    {
        println!("   {}", write.describe());
    }
    println!(
        "   score {} -> {}; next boundary live bombs {:?}",
        trace.score_before, trace.score_after, trace.bombs_after
    );
}

/// 【P157a】the silent witness for the other retirement: a bomb that reaches the gun is retired
/// by the bomb loop's own reach test, the same store arms the death countdown, and the frame's
/// late entry spends two more writes on that byte before the next boundary.
///
/// 【P156a】 pinned the one retirement that happens *above* [`BOMB_CONTACT_FLOOR`]. This is the
/// other side of the same gate, and the pair is what the ledger has been missing: a bomb record
/// stops being live in exactly two ways that matter to the player, and the frame tells them apart
/// on four counts — who writes `status` (shell leg `$6010` versus the bomb leg's own reach test
/// [`BOMB_GUN_REACH_STATUS_STORE`]), whether `old_status` moves in that frame (it does for the hit, it does not
/// for the reach, because the reach happens *after* the frame-tail mirror — which is the case
/// `updates.rs` describes as "`old_status` keeps the pre-kill status"), whether the record is
/// still moving that frame (a hit stops it dead, the reach moves it once more), and what the
/// frame pays (the hit pays 【P147a】's `+$19`; the reach pays **nothing** and instead arms the
/// countdown 【P151a】's death rides on).
///
/// The arming is the reading this batch exists for. 【P151a】 derived the death rule from the
/// domain's own model, 【P153a】 from the ride's boundary readings; neither had a `pc`. Now the
/// log has the whole of it inside one frame: the detonation's own `LDA #$FF`/`STA $42E8`
/// ([`GUN_DESTROY_TIMER_ARM`]), then the late entry seeing the `$FF` edge, calling
/// `explode_gun` and reloading 100 ([`GUN_TIMER_RELOAD`]), then the tick that makes the boundary
/// read 99 ([`GUN_TIMER_DEC`]) — 【P151a】's "装 `$64` 再 DEC ⇒ 边界上 `$63`", written out as
/// three stores in the order they happen.
///
/// What is **not** proven: one word, one law, one detonation. The row the reach test compares
/// against (`$6A61`'s `#$9B`, and `$6A6B`'s `#$AC` when the `$81` contact latch reads zero) is
/// 【P153a】's evidence and is *inferred* here from the fact that the frame's new row is past
/// `#$9B` and short of `#$AC`; `$81` itself was not watched. `explode_gun`'s own page writes are
/// 【P142a】 onward's territory, and the page-diff residual is unchanged.
#[test]
fn p157_a_bomb_that_reaches_the_gun_is_retired_by_its_own_reach_test() {
    /// The first detonation of 【P154a】's bomb-first ride at word `$0000`/seed 0.
    const DETONATION_FRAME: u32 = 5_054;
    /// The record the ride reported: slot 1, last row seen **156** — one row past the floor, and
    /// it is the *new* row (`$A1` below) that the reach test compares.
    const BOMB_SLOT: usize = 1;
    const LAST_ROW_SEEN: u8 = 156;
    const BOMB_AT_REACH: (u8, u8, u8) = (LAST_ROW_SEEN, 17, 151);
    /// The row the record moves to this frame (`0x9c + 5`), past the reach test's `#$9B` and
    /// short of the `#$AC` the test demands when `$81` reads zero.
    const ROW_AFTER_REACH: u8 = 0xa1;
    /// `$6A6F` — `STA $6B51,X` at `UpdateBombs_HitGun`, `A = 0` from `LDA #$00` at `$6A6D`
    /// (`DISASSEMBLY.md:4498-4506`). What follows it in the same tail is the burst
    /// (`JSR $6B2F`, 【P147a】's type-3 shrapnel) and the arming below.
    const BOMB_GUN_REACH_STATUS_STORE: u16 = 0x6A6F;
    /// `$6A79` — `STA $42E8`, the detonation tail's third write: 【P151a】's `$FF`.
    const GUN_DESTROY_TIMER_ARM: u16 = 0x6A79;
    /// `$41F9` — `STA $42E8` at `LateEntry_Explode`, `A = #$64` from `$41F7`, reached because the
    /// byte read `$FF` at `$41F0` and `JSR $6C06` (`explode_gun`) ran first
    /// (`DISASSEMBLY.md:508-512`).
    const GUN_TIMER_RELOAD: u16 = 0x41F9;
    /// `$41FC` — `DEC $42E8` at `LateEntry_NotNew`: the tick that turns 100 into the **99** every
    /// ride reading has been quoting (`DISASSEMBLY.md:514`).
    const GUN_TIMER_DEC: u16 = 0x41FC;
    /// `$6A57`/`$6A5E` — `STA $6B4F,X`/`STA $6B57,X`: the record's row and old row, written by
    /// the motion that puts it into reach two instructions before the reach test.
    const BOMB_OLD_ROW_STORE: u16 = 0x6A57;
    const BOMB_ROW_STORE: u16 = 0x6A5E;
    const LIVE_BOMB_STATUS: u8 = 0x03;
    const RETIRED: u8 = 0x00;
    /// The countdown before anything arms it: zero means "no death pending", which is also what
    /// the late entry counts down *to* when the last 99 finishes.
    const TIMER_UNARMED: u8 = 0x00;
    const TIMER_ARMED: u8 = 0xff;
    const TIMER_RELOADED: u8 = 0x64;
    /// 100 minus the one DEC the same frame already spends: the byte a boundary reads.
    const TIMER_AT_BOUNDARY: u8 = 0x63;

    let trace = p156_trace_frame(
        0,
        DETONATION_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );

    // 边界读数：这一枚是**地板下方**退役的那一类 —— 与 P156a 恰好分居闸门两侧。
    assert_eq!(
        trace.bombs_before,
        vec![(BOMB_SLOT, BOMB_AT_REACH.0, BOMB_AT_REACH.1, BOMB_AT_REACH.2)],
        "the frame traced is not the detonation the ride reported: the boundary held these live \
         bombs"
    );
    assert!(
        trace.bombs_before[0].1 >= BOMB_CONTACT_FLOOR,
        "row {LAST_ROW_SEEN} is back above the contact floor {BOMB_CONTACT_FLOOR}, so this frame \
         is 【P156a】's case and not the detonation"
    );

    // ★主读数一：写 status 的是炸弹段自己的可达判据，全帧只这一笔。
    let bomb_writes = trace.writes_to("bomb");
    let status_writes: Vec<&P156Write> = bomb_writes
        .iter()
        .copied()
        .filter(|w| w.at.field == "status")
        .collect();
    assert_eq!(
        status_writes.len(),
        1,
        "more than one store retired a bomb this frame: {}",
        trace.show(&status_writes)
    );
    let reach = status_writes[0];
    assert_eq!(
        (reach.pc, reach.at.slot, reach.old, reach.new),
        (
            BOMB_GUN_REACH_STATUS_STORE,
            BOMB_SLOT,
            LIVE_BOMB_STATUS,
            RETIRED
        ),
        "the store that retired the bomb was not the bomb leg's own reach test: {}",
        reach.describe()
    );

    // ★主读数二：`old_status` 这一帧**没动** —— 帧尾镜像跑在可达判据之前，所以它留着击杀前的
    // 状态，下一帧的擦除遍还得按旧行再擦一遍。P156a 那一帧它归零，两帧正好是 updates.rs 那两句
    // 的两条路径。
    assert!(
        bomb_writes.iter().all(|w| w.at.field != "old_status"),
        "the detonation frame also moved `old_status`, which is 【P156a】's order rather than \
         this one's: {}",
        trace.show(&bomb_writes)
    );

    // 记录这一帧还在动：先动行（旧行/新行），随后才是不久之后的可达判据。
    let old_row = bomb_writes
        .iter()
        .copied()
        .find(|w| w.at.field == "old_y")
        .unwrap_or_else(|| {
            panic!(
                "the record did not move its old row: {}",
                trace.show(&bomb_writes)
            )
        });
    let new_row = bomb_writes
        .iter()
        .copied()
        .find(|w| w.at.field == "y")
        .unwrap_or_else(|| {
            panic!(
                "the record did not move its row: {}",
                trace.show(&bomb_writes)
            )
        });
    assert_eq!(
        (
            old_row.pc,
            new_row.pc,
            old_row.new,
            new_row.old,
            new_row.new
        ),
        (
            BOMB_OLD_ROW_STORE,
            BOMB_ROW_STORE,
            BOMB_AT_REACH.0,
            BOMB_AT_REACH.0,
            ROW_AFTER_REACH
        ),
        "the row that reached the gun is not the row the ride reported: {} then {}",
        old_row.describe(),
        new_row.describe()
    );

    // ★主读数三：装死神的三笔写在同一帧里，顺序就是 P151a 那句话的顺序。
    let gun_writes = trace.writes_to("gun");
    assert_eq!(
        gun_writes
            .iter()
            .map(|w| (w.pc, w.old, w.new))
            .collect::<Vec<_>>(),
        vec![
            (GUN_DESTROY_TIMER_ARM, TIMER_UNARMED, TIMER_ARMED),
            (GUN_TIMER_RELOAD, TIMER_ARMED, TIMER_RELOADED),
            (GUN_TIMER_DEC, TIMER_RELOADED, TIMER_AT_BOUNDARY),
        ],
        "the death countdown is no longer armed, reloaded and ticked in that order: {}",
        trace.show(&gun_writes)
    );

    // 顺序：可达判据 → 装 `$FF` → 晚入口重装 100 → DEC。装定时器在退役之后，行写在退役之前。
    let order_of = |pc: u16| {
        trace
            .writes
            .iter()
            .position(|w| w.pc == pc)
            .unwrap_or_else(|| panic!("pc {pc:#06x} wrote nothing this frame"))
    };
    let motion = order_of(BOMB_ROW_STORE);
    let reach_order = order_of(BOMB_GUN_REACH_STATUS_STORE);
    let arm = order_of(GUN_DESTROY_TIMER_ARM);
    let reload = order_of(GUN_TIMER_RELOAD);
    let tick = order_of(GUN_TIMER_DEC);
    assert!(
        motion < reach_order && reach_order < arm && arm < reload && reload < tick,
        "the frame's order moved: motion {motion} / reach {reach_order} / arm {arm} / reload \
         {reload} / tick {tick}"
    );

    // 引爆不付分：命中付 +$19（P156a），引爆只把炮换成一枚倒计时。
    assert_eq!(
        trace.score_after, trace.score_before,
        "the detonation tail paid score this frame, which the hit is supposed to own: {} -> {}",
        trace.score_before, trace.score_after
    );
    assert!(
        trace.bombs_after.is_empty(),
        "the record survived its own reach test: {:?}",
        trace.bombs_after
    );
}

/// 【P158a】the frame **after** 【P157a】's detonation: the record is already dead, and the page
/// still has to be cleaned.
///
/// 【P157a】 left one sentence half-written. A bomb the shell leg shoots down loses `status` and
/// `old_status` in the same frame, so it is never seen again; a bomb that reaches the gun loses
/// only `status`, because the frame-tail mirror had already run — so `old_status` survives into
/// the next frame, and the next frame's erase pass is what takes the sprite off the page. The
/// ledger has been treating those as one event. This reads the follow-up frame: the byte that
/// keeps the dead bomb on the page, the `pc` that finally clears it, and what the death
/// countdown does on a frame with no new arming.
#[test]
#[ignore = "P158a probe"]
fn p158_probe_the_frame_after_the_detonation() {
    /// The detonation 【P157a】 traced, plus one.
    const ERASE_FRAME: u32 = 5_055;

    let trace = p156_trace_frame(0, ERASE_FRAME, p156_bombs_first_hand, p156_dense_trigger);
    println!(
        "boundary f{ERASE_FRAME}: pressed {} port {} aimed {:?} paddle_count {}",
        trace.pressed, trace.port, trace.aimed, trace.paddle_count
    );
    println!(
        "   live bombs (slot, y, x_hi, old_y) {:?}",
        trace.bombs_before
    );
    println!(
        "   record bytes at the boundary: {:?}",
        trace.bomb_status_before
    );
    println!(
        "   frame traced: {} steps, ends at {:#06x}",
        trace.steps, trace.end_pc
    );
    println!("   --- every watched byte that moved this frame ---");
    for write in &trace.writes {
        println!("   {}", write.describe());
    }
    println!("   --- bomb and gun writes only ---");
    for write in trace
        .writes_to("bomb")
        .into_iter()
        .chain(trace.writes_to("gun"))
    {
        println!("   {}", write.describe());
    }
    println!(
        "   score {} -> {}; next boundary live bombs {:?}",
        trace.score_before, trace.score_after, trace.bombs_after
    );
}

/// 【P158a】the silent witness for the follow-up frame: a bomb that detonated stays on the page
/// one frame longer than a bomb that was shot down, and one store — the same frame-tail mirror
/// 【P156a】 caught — is what ends it.
///
/// The pair 【P156a】/【P157a】 leaves behind is a **two-frame** lifecycle versus a **one-frame**
/// one, and this frame is the difference. At its boundary the record reads `status = 0`,
/// `old_status = 3`: no live census anywhere in this ledger would list it, yet the erase pass at
/// the head of the bomb loop (`$69E3` reading `old_status`, not `status`) still has a sprite to
/// take off the page. Then the mirror copies the dead `status` across, the redraw branch is
/// skipped, and the record is silent for good.
///
/// So a shell-leg kill is invisible one frame earlier than a gun-reach kill, and the reason is not
/// a decoration in the draw code: it is the *order* of two stores in the frame that killed it.
/// 【P156a】 read the order on the hit frame; this reads the consequence one frame later, on the
/// only two watched bytes the frame moves at all.
///
/// What is **not** proven: that the erase pass actually cleared the page bytes this frame —
/// `draw_bomb` writes HIRES, which is not in this watch set; what is witnessed here is that the
/// record asked for exactly one erase pass and then went quiet, plus the standing fidelity claim
/// (the whole 8,192-byte page matches the domain's own frame, byte for byte). The gate that keeps
/// the shells at home while the gun is a wreck (`$42E8 == 0` before the fire step, which
/// `sabotage_domain`'s `clock.rs` records) was not re-derived; this batch only notes that no
/// shell record byte moved at all this frame.
#[test]
fn p158_a_detonated_bomb_takes_one_more_frame_to_leave_the_page() {
    /// The frame after 【P157a】's detonation.
    const ERASE_FRAME: u32 = 5_055;
    /// The dead record, still half alive: `status` retired, `old_status` carrying the pre-kill
    /// live value 【P157a】's reach test could not reach (`LIVE_BOMB_STATUS` there).
    const BOMB_SLOT: usize = 1;
    const PRE_KILL_STATUS: u8 = 0x03;
    const RETIRED: u8 = 0x00;
    /// `$69FC` — `STA $6B49,X` at `UpdateBombs_SkipErase`, the same mirror 【P156a】 named, caught
    /// here doing the *other* job: retiring the record for good.
    const BOMB_OLD_STATUS_MIRROR: u16 = 0x69FC;
    /// `$41FC` — `DEC $42E8`: on a frame with nothing to arm, the countdown's write is the only
    /// thing the gun byte sees.
    const GUN_TIMER_DEC: u16 = 0x41FC;
    /// 99 at the previous boundary (【P157a】's reload minus its tick), 98 at this one.
    const TIMER_AT_LAST_BOUNDARY: u8 = 0x63;
    const TIMER_THIS_BOUNDARY: u8 = 0x62;

    let trace = p156_trace_frame(0, ERASE_FRAME, p156_bombs_first_hand, p156_dense_trigger);

    // 边界读数：一枚"已经死了但还留在页面上"的记录 —— 活名单里根本没有它。
    assert!(
        trace.bombs_before.is_empty(),
        "the frame traced is not the one after the detonation: the boundary still lists live \
         bombs {:?}",
        trace.bombs_before
    );
    assert_eq!(
        trace.bomb_status_before,
        vec![(0, RETIRED, RETIRED), (BOMB_SLOT, RETIRED, PRE_KILL_STATUS)],
        "the record that was supposed to be retired-but-erased does not read that way: {:?}",
        trace.bomb_status_before
    );

    // ★整帧对 bomb 记录的写只有一笔：帧尾镜像，把 old_status 也带走。
    let bomb_writes = trace.writes_to("bomb");
    assert_eq!(
        bomb_writes
            .iter()
            .map(|w| (w.pc, w.at.slot, w.at.field, w.old, w.new))
            .collect::<Vec<_>>(),
        vec![(
            BOMB_OLD_STATUS_MIRROR,
            BOMB_SLOT,
            "old_status",
            PRE_KILL_STATUS,
            RETIRED
        )],
        "the follow-up frame did more than mirror the dead status once: {}",
        trace.show(&bomb_writes)
    );

    // 记录不再动（没有行写），也没有第二次退役；擦除遍只跑这一次，此后彻底安静。
    assert_eq!(
        trace.bomb_status_after,
        vec![(0, RETIRED, RETIRED), (BOMB_SLOT, RETIRED, RETIRED)],
        "the record did not finish retiring this frame: {:?}",
        trace.bomb_status_after
    );

    // 死亡倒计时在没有新引爆的这一帧只被 DEC 一次：99 → 98。
    let gun_writes = trace.writes_to("gun");
    assert_eq!(
        gun_writes
            .iter()
            .map(|w| (w.pc, w.old, w.new))
            .collect::<Vec<_>>(),
        vec![(GUN_TIMER_DEC, TIMER_AT_LAST_BOUNDARY, TIMER_THIS_BOUNDARY)],
        "the countdown is not ticking down on its own any more: {}",
        trace.show(&gun_writes)
    );

    // 观察（不解释成因果）：整帧没有任何弹壳记录字节被写过 —— 枪刚被换成一枚倒计时。
    assert!(
        trace.writes_to("shell").is_empty(),
        "shell records moved on the frame after the detonation, so this frame is not as quiet as \
         the one 【P157a】 left behind: {}",
        trace.show(&trace.writes.iter().collect::<Vec<_>>()),
    );
    assert_eq!(
        trace.score_after, trace.score_before,
        "the erase frame paid score: {} -> {}",
        trace.score_before, trace.score_after
    );
}

/// 【P159a】the record watch plus the two collision bytes: the pass gate `$007F` the draw leg
/// arms and the latch `$0081` it raises.
///
/// The record block alone cannot answer 【P159a】's question. The static write-list the ledger
/// carries for `bomb_status` has five entries and four of them have been caught in a real frame
/// (`$5D04` arming, `$69BB` arrival, `$6010` the shell pass' clash tail, `$6A6F` the gun-reach
/// retire); the fifth — `$6B06`, the store inside the **bomb's own draw pass** — has never been
/// seen outside a hand-built fixture. That branch is reached through a page contact, not through
/// a record, so watching records can only ever show its *result*, and a result it shares with
/// `$6010` (status to zero, the same `bomb_shot_fx` tail). The two zero-page bytes are what tell
/// the routes apart while the frame is still running: the draw leg arms `$007F` at `$6A01` and
/// the kill branch raises `$0081` at `$6ADA` before it scans.
pub(crate) fn p159_watched_bytes(ram: &[u8]) -> Vec<(usize, u8)> {
    crate::domain_export::SHELL_RANGE
        .clone()
        .chain(crate::domain_export::BOMB_RANGE.clone())
        .chain(crate::domain_export::GUN_TIMER_RANGE.clone())
        .chain(crate::domain_export::CONTACT_GATE_RANGE.clone())
        .chain(crate::domain_export::CONTACT_LATCH_RANGE.clone())
        .map(|addr| (addr, ram[addr]))
        .collect()
}

/// 【P159a】trace one frame of the ride with the collision bytes in the watch.
fn p159_trace_frame(
    rng_seed: u16,
    stop_frame: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> P156Frame {
    p156_trace_frame_watched(
        rng_seed,
        stop_frame,
        hand,
        rule,
        p159_watched_bytes,
        &mut |_, _, _| {},
    )
}

/// Every frame in which the ride retired a bomb record.
///
/// `Ride` numbers the entry by the frame that **did** it and quotes the row from the previous
/// boundary (its own comment is explicit that the row is the one the hand could have aimed at),
/// so the two lists are already frame numbers of the frames to trace, not of the boundaries that
/// noticed. A first reading of these lists as notice frames traced one frame too early on all
/// four and found nothing to attribute, which is how the off-by-one got caught.
///
/// 【P156a】/【P157a】 each picked one frame out of these two lists by hand; this takes both lists
/// whole, because 【P159a】 is a question about the *whole* write-list and an answer gathered from
/// whichever frames were already interesting would not be one.
fn p159_kill_frames(ride: &Ride) -> Vec<u32> {
    let mut frames: Vec<u32> = ride
        .bombs_shot_down
        .iter()
        .map(|(frame, _, _)| *frame)
        .chain(ride.bombs_detonated.iter().map(|(frame, _)| *frame))
        .collect();
    frames.sort_unstable();
    frames.dedup();
    frames
}

/// The stores that took a `bomb[*].status` to zero during a traced frame.
fn p159_retire_writes(trace: &P156Frame) -> Vec<&P156Write> {
    trace
        .writes
        .iter()
        .filter(|w| w.at.record == "bomb" && w.at.field == "status" && w.new == 0)
        .collect()
}

/// 【P159a】probe: for **every** bomb this ride loses, name the `pc` that retired it, and say
/// whether the draw pass' own kill store (`$6B06`) is ever among them.
///
/// The two zero-page bytes print as counts rather than as a log on purpose. In a real frame
/// `$0081` is written hundreds of times — the score/garbage digits at `$540E`/`$543C`/`$546B`
/// reuse it as scratch — so "the latch byte changed" carries no information, and the only thing
/// worth printing is **which `pc`** wrote it and what value it stored. Same for `$007F`.
#[test]
#[ignore = "P159a probe"]
fn p159_probe_which_store_retires_each_bomb() {
    /// The power-on word the paddle band rides on by default.
    const SEED: u16 = 0;
    /// `$6010` — the shell pass' clash tail; `$6A6F` — the gun-reach retire; `$6B06` — the draw
    /// pass' own kill store, the one this batch went looking for.
    const ROUTES: [(&str, u16); 3] = [
        ("shell clash tail", 0x6010),
        ("gun reach retire", 0x6A6F),
        ("bomb draw pass", 0x6B06),
    ];

    let (ride, _notes) = ride_with_laws_seeded(SEED, p156_bombs_first_hand, p156_dense_trigger);
    println!(
        "ride: boundaries {} presses {} shots {}",
        ride.boundaries,
        ride.presses.len(),
        ride.shots.len()
    );
    println!(
        "      retired above the floor {:?}; at or below {:?}",
        ride.bombs_shot_down, ride.bombs_detonated
    );
    for frame in p159_kill_frames(&ride) {
        let trace = p159_trace_frame(SEED, frame, p156_bombs_first_hand, p156_dense_trigger);
        println!(
            "--- kill frame {frame}: {} steps, ends {:#06x}; live bombs at the boundary {:?}",
            trace.steps, trace.end_pc, trace.bombs_before
        );
        for write in p159_retire_writes(&trace) {
            println!("    RETIRES: {}", write.describe());
        }
        let mut seen: Vec<&str> = Vec::new();
        for (name, pc) in ROUTES {
            if trace.writes.iter().any(|w| w.pc == pc) {
                seen.push(name);
            }
        }
        println!("    routes present this frame: {seen:?}");
        let record: Vec<String> = trace
            .writes
            .iter()
            .filter(|w| w.at.record != "page")
            .map(|w| w.describe())
            .collect();
        println!("    record bytes that moved ({}):", record.len());
        for line in record {
            println!("      {line}");
        }
        let raised: Vec<String> = trace
            .writes
            .iter()
            .filter(|w| w.at.record == "page" && w.at.field == "contact_latch" && w.new == 1)
            .map(|w| w.describe())
            .collect();
        println!("    latch raised to 1: {raised:?}");
        let mut by_pc: std::collections::BTreeMap<u16, usize> = Default::default();
        for write in trace.writes.iter().filter(|w| w.at.record == "page") {
            *by_pc.entry(write.pc).or_default() += 1;
        }
        println!("    zero-page writes by pc: {by_pc:?}");
        println!(
            "    score {} -> {}; live bombs next boundary {:?}",
            trace.score_before, trace.score_after, trace.bombs_after
        );
    }
}

/// 【P159a】the bomb's own draw pass **is** reached by a real ride — it finds ink under the sprite
/// it is drawing and raises the contact latch — and it still retires nothing, because the store
/// this ledger was missing sits *after* a shell scan that found no shell to credit.
///
/// The static write-list for `bomb_status` has five entries. 【P159a】 put the ride's whole bomb
/// roster through the frame trace (`p159_probe_which_store_retires_each_bomb`, the four frames
/// 【P154a】's witness already pins as this ride's roster: **f4,966 `$6010`**, and **f5,054 /
/// f5,117 / f5,183 all `$6A6F`**) and `$6B06` is in none of them. So the answer to the candidate
/// "catch the draw pass' kill in a real frame" is not "not yet" but a mechanism: the two routes
/// are *ordered*, and the earlier one owns the overlap. The shell pass runs first and tests the
/// shell against the bomb's **old** geometry with a four-row window and a two-byte column
/// tolerance (`$5FD1-$6006`), so an overlap both passes could see is eaten by the shell pass
/// before the bomb is drawn at all. What the trace can now show — and this is the positive half
/// of this witness — is that the draw pass' branch is not dead code on a real board:
///
/// * on 【P157a】's frame it reached `DrawBomb_CheckComm` and raised `$0081` from `$6ADA`, which
///   needs *both* halves of the gate: the sprite byte coming back out of the page unequal to
///   itself, and the pass gate `$007F` armed (this frame's erase leg cleared it at `$69DB`, the
///   draw leg armed it at `$6A01`);
/// * the scan that follows found nothing, so neither `$6B01` nor `$6B06` ran, and the record was
///   retired later in the frame by the gun-reach store instead;
/// * on the next retirement the latch still went up — but from `$62FF`, another pass' store, so
///   even "the latch is up this frame" says nothing without the `pc`.
///
/// That last point is why the two zero-page bytes entered the watch as *named* bytes rather than
/// as flags: in these frames `$0081` is written 200–250 times, almost all of it the score and
/// garbage digits at `$540E`/`$543C`/`$546B` reusing it as scratch, and `$007F` likewise belongs
/// to the shell pass (`$5F2B` leaves the shell's own row there), to `$62F2`/`$63AA`, and to the
/// bomb pass. **A byte-watch on the contact latch is not a witness for it; the `pc` is.** That is
/// 【P159a】's answer to "put `$81` in the observation set", and it is a negative one.
///
/// Cost, stated plainly: two full rides plus two traced frames, ~13 s. It buys a mechanism
/// (ordering) where the ledger had a gap, and one frame nobody had looked at (f5,117).
///
/// What is **not** proven: that no ride anywhere retires a bomb through `$6B06` — one word
/// (`$0000`), one law, this roster of four; that the scan's three tests are the reason it missed
/// (the tests compare a row, a byte column and a pixel mask against the drawing pass' own
/// scratch, none of which is in this watch); and the standing list — page bytes the erase and
/// draw legs write are still outside the observation set, the law still lives in the test rather
/// than in the domain, and no residual in the whole-frame diff closed.
#[test]
fn p159_the_draw_pass_raises_its_latch_in_a_real_frame_and_still_retires_nothing() {
    /// 【P157a】's gun-reach frame — and, as it turns out, the one frame of the ride where the
    /// bomb's own draw pass found real ink under the sprite it was drawing.
    const DRAW_CONTACT_FRAME: u32 = 5_054;
    /// The ride's third retirement (last row 170, i.e. below the floor). No batch had traced it.
    const SECOND_REACH_FRAME: u32 = 5_117;
    /// `$6AD8 LDA #$01` / `$6ADA STA $81` — the head of `DrawBomb_CheckComm`.
    const DRAW_LATCH_RAISE: u16 = 0x6ADA;
    /// `$6B01 STA $431D,X` — the scan found a shell and that slot's twin byte pays for it.
    const DRAW_TWIN_STORE: u16 = 0x6B01;
    /// `$6B06 STA $6B51,X` — the draw pass' own retirement of the bomb record. ★Not once seen
    /// outside a hand-built fixture.
    const DRAW_KILL_STORE: u16 = 0x6B06;
    /// `$6A6F` — the gun-reach retire, which is what took both of these records.
    const GUN_REACH_RETIRE: u16 = 0x6A6F;
    /// `$6A79` — the detonation tail's arming store for the gun-destroy countdown.
    const DETONATION_ARM: u16 = 0x6A79;
    /// `$62FF` — another sprite pass' latch store, and the only raise the second frame sees.
    const OTHER_PASS_LATCH: u16 = 0x62FF;
    const LIVE: u8 = 0x03;
    const RETIRED: u8 = 0x00;
    const BOMB_SLOT: usize = 1;
    /// 【P157a】 armed the countdown from zero; this one lands while the gun is **already** a
    /// wreck, so the store's old value is a countdown in progress (37 frames left), not `0`.
    const TIMER_MID_WRECK: u8 = 0x25;

    let raises = |trace: &P156Frame| -> Vec<(u16, u8)> {
        trace
            .writes
            .iter()
            .filter(|w| w.at.record == "page" && w.at.field == "contact_latch" && w.new == 1)
            .map(|w| (w.pc, w.old))
            .collect()
    };
    let ran = |trace: &P156Frame, pc: u16| trace.writes.iter().any(|write| write.pc == pc);

    // ── f5,054：摸到墨的那一帧 ─────────────────────────────────────────────────
    let contact = p159_trace_frame(
        0,
        DRAW_CONTACT_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(
        p159_retire_writes(&contact)
            .iter()
            .map(|w| (w.pc, w.at.slot, w.old, w.new))
            .collect::<Vec<_>>(),
        vec![(GUN_REACH_RETIRE, BOMB_SLOT, LIVE, RETIRED)],
        "the frame that was supposed to be a gun-reach retirement retired something else: {}",
        contact.show(&contact.writes.iter().collect::<Vec<_>>()),
    );
    // ★真实帧里绘制遍真的跑到了 `DrawBomb_CheckComm`：整帧把接触闩这个字节从 0 抬到 1 的**改动**
    // 只有一笔，pc 就是 `DrawBomb_CheckComm` 的头。【P160a】勘正措辞：`raises` 读的是逐字节差分，
    // 只报"字节动了"；`STA $81` 这一笔在帧里其实**执行多次**（每摸到一次墨、扫描跑一遍就跑一次），
    // 只有第一次把 0 抬到 1。"执行次数"与"改动次数"是两个数，见 p160_ 证人与 `P160Scan::latch_stores`。
    assert_eq!(
        raises(&contact),
        vec![(DRAW_LATCH_RAISE, RETIRED)],
        "the bomb's own draw pass did not raise the latch on this frame, so the branch this \
         batch is about was never reached: {:?}",
        raises(&contact),
    );
    // 抬了闩、跑了扫描，扫描没有交人：扫描之后的两笔写一笔都没发生。
    for pc in [DRAW_TWIN_STORE, DRAW_KILL_STORE] {
        assert!(
            !ran(&contact, pc),
            "the scan credited a shell this frame ({pc:#06x}), so the ordering story below is \
             wrong and the draw pass did kill here",
        );
    }
    assert_eq!(
        contact.score_after, contact.score_before,
        "a draw pass that found no shell still paid score: {} -> {}",
        contact.score_before, contact.score_after
    );

    // ── f5,117：这一帧抬闩的不是炸弹绘制遍 ──────────────────────────────────────
    let other = p159_trace_frame(
        0,
        SECOND_REACH_FRAME,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(
        p159_retire_writes(&other)
            .iter()
            .map(|w| (w.pc, w.at.slot, w.old, w.new))
            .collect::<Vec<_>>(),
        vec![(GUN_REACH_RETIRE, BOMB_SLOT, LIVE, RETIRED)],
        "the ride's third retirement is not the second gun-reach this witness expects: {}",
        other.show(&other.writes.iter().collect::<Vec<_>>()),
    );
    assert_eq!(
        raises(&other),
        vec![(OTHER_PASS_LATCH, RETIRED)],
        "\"the latch is up this frame\" is not a witness for the bomb pass: on this frame the \
         raise comes from another pass, and the byte alone could not tell the two apart: {:?}",
        raises(&other),
    );
    for pc in [DRAW_LATCH_RAISE, DRAW_TWIN_STORE, DRAW_KILL_STORE] {
        assert!(
            !ran(&other, pc),
            "the draw pass did run its kill branch on the second frame after all ({pc:#06x})",
        );
    }
    // 顺带钉一个数字，机理留给下一批：这枚引爆落在炮已经是一枚倒计时的中途，装 $FF 的那一笔
    // 旧值不是 0（【P157a】那一帧是 0），而晚入口仍把它重装成 $64 再 DEC。
    let arm = other
        .writes
        .iter()
        .find(|w| w.pc == DETONATION_ARM)
        .expect("the detonation tail armed the countdown on this frame");
    assert_eq!(
        (arm.old, arm.new),
        (TIMER_MID_WRECK, 0xff),
        "the second detonation no longer lands on a gun that is already counting down: {}",
        arm.describe()
    );
    assert_eq!(
        other.score_after, other.score_before,
        "a detonation paid score on a frame that already had a wreck counting: {} -> {}",
        other.score_before, other.score_after
    );
}

/// 绘制遍扫描本体 `$6AE2-$6B0F`：逐槽判据的循环、命中路径、以及跳下一槽那一步。`$6B18`（Bail）与
/// `$6B1C`（Return）会把 X 换回精灵索引，故意排除在外。
const SCAN_FIRST_PC: u16 = 0x6AE2;
/// 见 [`SCAN_FIRST_PC`]。
const SCAN_LAST_PC: u16 = 0x6B0F;

/// `$6AE7 CPY $77` 这一笔所在处 —— 扫描的第二关：把那一槽在扫描视图里的行与绘制遍
/// 摸到墨时脚下那一行（`$0077`，[`crate::domain_export::SCAN_ROW_ZP`]）比。行不同即送走。
const SCAN_GATE_ROW_PC: u16 = 0x6AE7;
/// `$6AEE` 这一笔所在处 —— 第三关的入口：拿扫描那一列去查 `$4EDE` 表，再和 `$007B`
/// （[`crate::domain_export::SCAN_BYTE_ZP`]，绘制遍存下的字节下标）比。
const SCAN_GATE_COLUMN_PC: u16 = 0x6AEE;
/// `$6AF8` 这一笔所在处 —— 列也对上了，正要做 `$4FF6` 像素掩码与 `$007C`
/// （[`crate::domain_export::SCAN_MASK_ZP`]）的 AND。
const SCAN_GATE_PIXEL_PC: u16 = 0x6AF8;
/// `$6AFF` 这一笔所在处 —— 四关全过：扫描把这个槽记成了凶手（随后 `$6B01` 归零孪生字节）。
const SCAN_KILL_PC: u16 = 0x6AFF;
/// `$6ADA STA $81` —— `DrawBomb_CheckComm` 的头，绘制遍摸到墨时把接触闩写 1。本批数它**执行了几次**
/// （每摸到一次墨、扫描跑一遍就跑一次），与"字节改动了几次"是两码事（见 [`P160Scan::latch_stores`]）。
const DRAW_PASS_LATCH_STORE_PC: u16 = 0x6ADA;
/// `$6A6F` —— 绘制遍里退役炸弹记录那一笔的所在处，用来把扫描和退役排进同一帧内顺序。
const DRAW_PASS_RETIRE_PC: u16 = 0x6A6F;

/// 【P160a】一步落在绘制遍扫描里的全部读数：槽号、那个槽的三个字节、以及绘制遍存在零页上的
/// 三条判据对象。
///
/// 这些值**不需要变化**就能决定分支走哪边，所以逐字节差分（`P156Write`）永远看不见它们——这正是
/// [`p156_trace_frame_watched`] 的 `tap` 存在的理由。
#[derive(Debug, Copy, Clone)]
struct P160ScanStep {
    step: u64,
    pc: u16,
    slot: usize,
    /// `$42F5,X` —— 扫描自己那一份"这一槽活不活"的字节。**别读成弹壳记录的 `active`**：扫描按
    /// 五字节一槽走，记录是九字节一条，同一个字节在两个视图里落在不同字段上（域里
    /// `BombScanWindow::from_shell_records` 记的就是这件事）。本批只报机器读到什么。
    slot_byte: u8,
    /// `$42F6,X` —— 扫描拿来查两张表的列（`$6AEE`）。同样**不等于**记录的 `x_hi`。
    window_x: u8,
    /// `$42F8,X` —— 扫描拿来和 `$0077` 比的那一行（`$6AE7`）。同样**不等于**记录的 `y_hi`。
    window_row: u8,
    /// `$431D,X` —— 孪生字节，命中时由 `$6B01` 归零。
    twin: u8,
    /// `$0077` —— 绘制遍摸到墨时脚下那一行。
    row: u8,
    /// `$007B` —— 绘制遍存下的字节下标，`$6AF4` 拿扫描那一列去比它。
    byte_scratch: u8,
    /// `$007C` —— 撞上的那个精灵字节，`$6AFB` 把弹壳的像素掩码与它 AND。
    mask: u8,
    /// `$4EDE[扫描那一列]` —— 表里查出来的字节列。
    column: u8,
    /// `$4FF6[扫描那一列]` —— 表里查出来的像素掩码。
    pixel: u8,
}

/// 【P160a】一帧里绘制遍扫描跑过没有、跑成什么样、以及在步轴上的哪一段。
#[derive(Debug, Default)]
struct P160Scan {
    steps: Vec<P160ScanStep>,
    /// 帧里**第一次**把接触闩从 0 抬到 1 的步号；`None` ＝ 这一帧字节从没被抬起来过。
    latch_step: Option<u64>,
    /// 帧里 `$6ADA` 这个 `STA $81` **执行了几次**。★差分只报"字节动了"，扫描却每摸到一次墨就跑
    /// 一遍：把"写了几次"和"改动了几次"分成两个数，是【P159a】那句措辞换来的教训。
    latch_stores: usize,
    /// 退役记录那一笔（`$6A6F`）的步号，用来把扫描和退役排进同一个帧内顺序。
    retire_step: Option<u64>,
    /// 扫描本体跑了多少遍（`$6AE2` 的访问数 / 槽数）。
    passes: usize,
}

impl P160Scan {
    /// 把录下的步切成一次次访问（一次访问从 `$6AE2` 起），并说这次访问最远走到了哪条判据。
    ///
    /// 判据的顺序就是机器写死的顺序：槽活着吗（`$6AE5`）→ 行对不对（`$6AEC`）→ 字节列对不对
    /// （`$6AF6`）→ 像素掩码与不为零（`$6AFD`）。四关全过才有 `$6AFF` 那一支。
    fn verdicts(&self) -> Vec<(usize, &'static str, P160ScanStep)> {
        let mut out: Vec<(usize, &'static str, P160ScanStep)> = Vec::new();
        let mut visit: Vec<&P160ScanStep> = Vec::new();
        for step in &self.steps {
            if step.pc == SCAN_FIRST_PC && !visit.is_empty() {
                out.push(classify(&visit));
                visit.clear();
            }
            visit.push(step);
        }
        if !visit.is_empty() {
            out.push(classify(&visit));
        }
        out
    }

    /// 扫描跑了几遍（八槽一圈算一遍）。
    fn pass_count(&self) -> usize {
        self.verdicts().len() / sabotage_domain::SHELL_SLOTS
    }
}

/// 一次访问的判决：走得越远，说的越多。
fn classify(visit: &[&P160ScanStep]) -> (usize, &'static str, P160ScanStep) {
    let reached = |pc: u16| visit.iter().any(|s| s.pc == pc);
    let outcome = if reached(SCAN_KILL_PC) {
        "★四关全过：扫描把这个槽记成了凶手"
    } else if reached(SCAN_GATE_PIXEL_PC) {
        "行对、列对，像素掩码 AND 为零"
    } else if reached(SCAN_GATE_COLUMN_PC) {
        "行对上了，字节列对不上"
    } else if reached(SCAN_GATE_ROW_PC) {
        "第一关过、第二关退：行对不上（`$6AE7 CPY $77` 不相等）"
    } else {
        "第一关就退：`$42F5,X` 读到零"
    };
    let last = **visit.last().expect("a visit has at least one step");
    (last.slot, outcome, last)
}

/// 【P160a】把一帧的绘制遍扫描整个读下来：每一步比的是什么、每一条判据把谁送走了。
fn p160_trace_scan(rng_seed: u16, stop_frame: u32) -> (P156Frame, P160Scan) {
    let mut scan = P160Scan::default();
    let trace = p156_trace_frame_watched(
        rng_seed,
        stop_frame,
        p156_bombs_first_hand,
        p156_dense_trigger,
        p159_watched_bytes,
        &mut |m, pc, step| {
            if pc == DRAW_PASS_LATCH_STORE_PC {
                if scan.latch_step.is_none() {
                    scan.latch_step = Some(step);
                }
                scan.latch_stores += 1;
            }
            if pc == DRAW_PASS_RETIRE_PC {
                scan.retire_step = Some(step);
            }
            if !(SCAN_FIRST_PC..=SCAN_LAST_PC).contains(&pc) {
                return;
            }
            let slot = usize::from(m.cpu.x) / crate::domain_export::SHELL_SCAN_STRIDE;
            if slot >= sabotage_domain::SHELL_SLOTS {
                return;
            }
            let ram = m.ram();
            let window = crate::domain_export::SHELL_SCAN_BASE
                + slot * crate::domain_export::SHELL_SCAN_STRIDE;
            let twin = crate::domain_export::SHELL_SCAN_TWIN_BASE
                + slot * crate::domain_export::SHELL_SCAN_STRIDE;
            let window_x = ram[window + 1];
            scan.steps.push(P160ScanStep {
                step,
                pc,
                slot,
                slot_byte: ram[window],
                window_x,
                window_row: ram[window + 3],
                twin: ram[twin],
                row: ram[crate::domain_export::SCAN_ROW_ZP],
                byte_scratch: ram[crate::domain_export::SCAN_BYTE_ZP],
                mask: ram[crate::domain_export::SCAN_MASK_ZP],
                column: ram[crate::domain_export::XC_TO_BYTE_TABLE + usize::from(window_x)],
                pixel: ram[crate::domain_export::XC_TO_PIXEL_TABLE + usize::from(window_x)],
            });
        },
    );
    scan.passes = scan.pass_count();
    (trace, scan)
}

/// 【P160a】探针：摸到墨的那一帧，扫描每一遍到底比了什么、谁被哪一关送走。
#[test]
#[ignore = "P160a probe"]
fn p160_probe_what_the_draw_pass_scan_compared() {
    for frame in [5_054u32, 4_966, 5_117, 5_183] {
        let (trace, scan) = p160_trace_scan(0, frame);
        println!(
            "--- f{frame}: {} steps | $6ADA 执行 {} 次（首次步号 {:?}）| 扫描 {} 遍 {} 步 | 退役 $6A6F 步号 {:?}",
            trace.steps,
            scan.latch_stores,
            scan.latch_step,
            scan.passes,
            scan.steps.len(),
            scan.retire_step,
        );
        let verdicts = scan.verdicts();
        let mut outcomes: std::collections::BTreeMap<&str, usize> = Default::default();
        for (_, outcome, _) in &verdicts {
            *outcomes.entry(outcome).or_default() += 1;
        }
        println!("    判决分布: {outcomes:?}");
        // 每一遍的三个判据对象（行／字节下标／掩码）＋那一遍里离命中最近的槽
        let mut by_pass: Vec<(u64, u8, u8, u8, Vec<String>)> = Vec::new();
        for (n, (slot, outcome, last)) in verdicts.iter().enumerate() {
            let key = (last.row, last.byte_scratch, last.mask);
            if n % sabotage_domain::SHELL_SLOTS == 0 {
                by_pass.push((
                    last.step,
                    last.row,
                    last.byte_scratch,
                    last.mask,
                    Vec::new(),
                ));
            }
            by_pass
                .last_mut()
                .expect("a pass is pushed before its slots")
                .4
                .push(format!(
                    "slot {slot} {outcome}｜槽字节 {:#04x} 孪生 {:#04x} 窗列 {:#04x}｜行 {:#04x} vs {:#04x}                     ｜列表 {:#04x} vs {:#04x}｜像素 {:#04x}&{:#04x}={:#04x}",
                    last.slot_byte,
                    last.twin,
                    last.window_x,
                    last.window_row,
                    last.row,
                    last.column,
                    last.byte_scratch,
                    last.pixel,
                    last.mask,
                    last.pixel & last.mask
                ));
            let _ = key;
        }
        for (step, row, byte, mask, slots) in by_pass {
            println!(
                "    pass 起于步 {step}：行 {:#04x} 字节下标 {:#04x} 掩码 {:#04x}",
                row, byte, mask
            );
            for line in slots {
                println!("      {line}");
            }
        }
    }
}

/// 【P160a·证人】摸到墨的那一帧（f5,054），绘制遍的接触扫描到底比了什么、谁被哪一关送走，
/// 并据此勘正【P159a】那句"整帧把闩抬到 1 的只有一笔"的口径。
///
/// 用 seed 0／词 `$0000`／炸弹优先律／dense 扳机（与探针同一路骑法）跑到第 5,054 帧，逐步 tap：
/// - `$6ADA`（[`DRAW_PASS_LATCH_STORE_PC`]，`STA $81`）**执行 6 次**，恰好等于扫描跑的遍数；
///   但接触闩这个字节**只在第一次**被从 0 抬到 1（[`P160Scan::latch_step`] 给首次步号）。
///   ★这就是勘正：【P159a】的逐字节差分只报"字节动了"，于是读起来像"只发生一次"；真相是
///   每摸到一次墨扫描就跑一遍、`$6ADA` 就跑一次，**执行次数与改动次数是两个数**。
/// - 扫描跑了 6 遍 × [`sabotage_domain::SHELL_SLOTS`] 槽 ＝ 48 次访问，**没有一次被记成凶手**：
///   每槽要么 `$42F5,X` 读到零（空槽）当场退，要么过了活着的关却死在
///   `$6AE7 CPY $77`（[`SCAN_GATE_ROW_PC`]，行对不上）。没有一槽走到列／像素关，更没人过四关。
/// - 因此 `$6B01`/`$6B06` 都没跑，记录最后仍由 `$6A6F`（[`DRAW_PASS_RETIRE_PC`]）退役，
///   退役步号晚于首次抬闩（同一帧内的先后）。
/// - 对照帧 f4,966（弹壳先吃掉那一帧）：绘制遍连 `CheckComm` 分支都没进 —— `$6ADA` **执行 0 次**、
///   扫描 **0 遍**、接触闩从没被抬起来过。
///
/// 没证什么：只证了 seed 0／这一趟／这两帧；其它词、难度 1、更多颗的世界下扫描会不会真交人，本批没碰。
/// 代价：两次整程骑法到第 5,054／4,966 帧并全程 tap，约十秒级。
#[test]
fn p160_the_draw_pass_scan_runs_every_pass_and_nominates_no_one() {
    // ── 摸到墨的那一帧：扫描跑了多遍，一笔都没把人记成凶手 ──────────────────
    let (_, scan) = p160_trace_scan(0, 5_054);
    assert!(
        scan.latch_step.is_some(),
        "f5,054 should raise the contact latch at least once (draw pass touched page ink)"
    );
    assert!(
        scan.passes >= 2,
        "f5,054's scan should loop more than once; saw {} passes",
        scan.passes
    );
    // ★勘正：执行次数 == 遍数（每摸墨一遍跑一遍），但字节只被改动一次 —— 两个数要分开立。
    assert_eq!(
        scan.latch_stores, scan.passes,
        "the latch store runs once per scan pass (执行次数), not once per byte change (改动次数)"
    );
    assert!(
        scan.latch_stores > 1,
        "the correction is that $6ADA executes repeatedly while the byte changes once; saw {} stores",
        scan.latch_stores
    );

    let verdicts = scan.verdicts();
    assert_eq!(
        verdicts.len(),
        scan.passes * sabotage_domain::SHELL_SLOTS,
        "each pass visits every shell slot once"
    );
    assert!(
        !verdicts.iter().any(|(_, o, _)| o.contains('★')),
        "the draw-pass scan must NOT nominate any slot as the killer on this frame"
    );
    // 每一槽都死在前两关：空槽当场退，活槽死在行判据。
    assert!(
        verdicts
            .iter()
            .all(|(_, o, _)| { o.contains("第一关就退") || o.contains("行对不上") }),
        "every slot should be turned away at the liveness gate or the row gate; \
         none should reach the column/pixel gates"
    );
    // 退役排在抬闩之后（同一帧内）。
    assert!(
        scan.retire_step.is_some() && scan.retire_step > scan.latch_step,
        "the bomb record retires ($6A6F) after the draw pass first raised its latch"
    );

    // ── 对照帧：弹壳先吃掉，绘制遍根本没进 CheckComm ────────────────────────
    let (_, other) = p160_trace_scan(0, 4_966);
    assert_eq!(
        other.latch_stores, 0,
        "on the frame the shell ate first, the draw pass never reached CheckComm ($6ADA)"
    );
    assert_eq!(
        other.passes, 0,
        "no scan pass ran at all on the shell-eaten frame"
    );
    assert!(
        other.latch_step.is_none(),
        "the contact latch was never raised on the shell-eaten frame"
    );
}

// ── 【P163b】没有模拟器的骑行：手在域里，板子不在场 ──────────────────────────

#[derive(Debug)]
/// 【P163b】What a domain-driven ride is judged on: the same readings [`HandNotes`] reports for
/// the machine-paired ride, so the two can be put side by side and differ in exactly one thing —
/// whether a 6502 was running.
struct PolicyRide {
    /// The frame whose tick set the restart latch. The paired ride calls the same frame the
    /// boundary on which its fused run answers `KEYLOOP`.
    death_frame: u32,
    /// Boundaries where the law named an angle, the death frame included — [`HandNotes::aimed`].
    aimed: usize,
    /// Boundaries where the barrel had reached the angle the law asked for **one boundary
    /// earlier** — [`HandNotes::on_target`]'s definition, lag included.
    on_target: usize,
    /// The widest miss, in angle units.
    worst_error: u8,
    /// Boundaries the trigger rule pressed on. Frame 0 is not one of them by construction —
    /// 【P147a】's premise is that the hand has seen nothing yet.
    presses: u32,
    /// The high-water mark of the score pair, which in this game is also the ammunition budget.
    max_score: u16,
}

/// The aiming-law signature [`Game::tick_with_policy`] takes: a reading of the boundary in, an
/// asked-for angle out. Named because the probe below tabulates several of them.
type AimLaw = fn(&sabotage_domain::BoundarySight<'_>) -> Option<u8>;

/// The trigger-law signature [`Game::tick_with_policy`] takes: the two readings P150a measured
/// in, one frame's press out.
type TriggerLaw = fn(&sabotage_domain::TriggerSight) -> bool;

/// The count the paired ride's `count_of` closure answers for a port position, spelled with the
/// same two steps so frame 0 is fed the same count ([`read_paddle_count_in_window`]'s own model
/// of P144a's poll loop).
fn port_count(pos: f64) -> u8 {
    let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
    read_paddle_count_in_window(window)
}

/// 【P163b】's reading: the emulator-free ride on the boot's own power-on RNG word.
///
/// 【P164a】split the seed out of it so the same claim can be tested where no ledger number exists;
/// this is [`domain_ride_with_policy_seeded`] at `rng_seed = 0`, which is the case every
/// 【P147a】–【P154a】 number was measured on.
fn domain_ride_with_policy(aim: AimLaw, trigger: TriggerLaw) -> PolicyRide {
    domain_ride_with_policy_seeded(0, aim, trigger)
}

/// 【P163b】The 【P147a】 ride with **no emulator in the room**.
///
/// Why this is an observation and not a tautology: every death frame this file quotes was
/// measured on the **board**, and what made those numbers say anything about the domain was a
/// second model ridden beside the board with `diff_fields` empty and the whole 8,192-byte page
/// byte-identical at every boundary. That makes the domain's own life an *implication* of the
/// board's. Here nothing but [`Game`] is constructed — the same seeded opening seam, the
/// domain's own aiming law and trigger rule, and [`Game::tick_with_policy`] for every frame
/// after the opening.
///
/// Frame 0 stays outside the policy for the reason 【P147a】 gave: the opening seam consumes that
/// frame's input, and a hand that has seen nothing has not made a decision. Its count is built by
/// the same wiring with `$42DE` read as the steering port, which is the convention the paired
/// ride uses for the boundary before a domain exists (`map_or(1, …)`).
fn domain_ride_with_policy_seeded(rng_seed: u16, aim: AimLaw, trigger: TriggerLaw) -> PolicyRide {
    let first = sabotage_domain::policy_input_for(
        GUN_ANGLE_AT_FIRST_BOUNDARY,
        sabotage_domain::STEERING_PADDLE,
        None,
        false,
    );
    let mut game = opening_from_press_seeded(
        rng_seed,
        Bcd16::ZERO,
        STEER_CODE,
        [port_count(0.0), port_count(steer_zigzag_port(0))],
        first.paddle_count,
        first.paddle_buttons,
    );
    let mut out = PolicyRide {
        death_frame: 0,
        aimed: 0,
        on_target: 0,
        worst_error: 0,
        presses: 0,
        max_score: game.snapshot().score.value(),
    };
    // The hand is judged one boundary behind its own decision, exactly as [`ride_with_laws_seeded`]
    // judges it: what the law asked for at frame `f - 1` is scored against the barrel frame `f`
    // settled on, because a player reads the screen between frames and the barrel answers a
    // frame later. Frame 0 has no ask to score — the opening seam consumed it — which is why this
    // starts empty instead of at the angle the boot left.
    let mut asked: Option<u8> = None;
    let mut frame = 1u32;
    loop {
        // The ask is read here as well so the hand's own decisions can be counted; it is the
        // same reading `tick_with_policy` takes a line later, from the same pre-frame snapshot.
        let asking = game.snapshot().boundary_sighting().aim_with(aim);
        let input = game.tick_with_policy(aim, trigger);
        if input.paddle_buttons[0] {
            out.presses += 1;
        }
        if asking.is_some() {
            out.aimed += 1;
        }
        if let Some(wanted) = asked {
            let got = game.snapshot().current_gun_angle;
            if wanted == got {
                out.on_target += 1;
            }
            out.worst_error = out.worst_error.max(wanted.abs_diff(got));
        }
        asked = asking;
        out.max_score = out.max_score.max(game.snapshot().score.value());
        if game.snapshot().awaits_key {
            out.death_frame = frame;
            break;
        }
        frame += 1;
        assert!(frame < 20_000, "the domain-only ride stopped dying at all");
    }
    out
}

/// 【P163b】The domain replays the lives the board measured, with nothing but itself in the loop.
///
/// The numbers on the right of each assert are 【P152a】/【P153a】's readings **off the board**:
/// the hand aimed 1,598 times, saw the barrel on its ask 791 of them, missed by at most 40 angle
/// units, and died at frame 2,033; the lead law aimed 3,950 times, hit 1,952, missed by at most
/// 34, and died at 5,219; the bomb law aimed 4,028 times, hit 1,978, missed by at most 52, and
/// died at 5,282; and the plain law with the empty-chamber rule died at 1,282. **Ten readings,
/// no emulator** — and no re-measurement of what the laws are worth. That claim stays where it
/// was: a session needs no 6502 to have the same player.
#[test]
fn p163_the_domain_alone_replays_the_rides_lives() {
    let lowest = domain_ride_with_policy(
        sabotage_domain::aim_at_nearest_threat,
        sabotage_domain::press_while_steerable,
    );
    assert_eq!(
        lowest.death_frame, 2_033,
        "the domain alone no longer dies where the board died on 【P152a】's law: {lowest:?}"
    );
    assert_eq!(
        lowest.aimed, 1_598,
        "the hand stopped aiming as often: {lowest:?}"
    );
    assert_eq!(
        lowest.on_target, 791,
        "the barrel stopped settling on the ask as often: {lowest:?}"
    );
    assert_eq!(lowest.worst_error, 40, "the widest miss moved: {lowest:?}");

    // The same law with 【P150a】's **empty-chamber** rule. 【P152a】 measured 1,282 against the
    // board, and said what the number is worth: the aiming law buys 578 frames over the same
    // trigger with no aiming at all.
    let sparing = domain_ride_with_policy(
        sabotage_domain::aim_at_nearest_threat,
        sabotage_domain::press_when_chamber_clear,
    );
    assert_eq!(
        sparing.death_frame, 1_282,
        "the domain alone no longer dies where the board died on the empty-chamber rule: {sparing:?}"
    );

    let lead = domain_ride_with_policy(
        sabotage_domain::lead_nearest_threat,
        sabotage_domain::press_while_steerable,
    );
    assert_eq!(
        lead.death_frame, 5_219,
        "the domain alone no longer dies where the board died on 【P153a】's lead law: {lead:?}"
    );
    assert_eq!(
        lead.aimed, 3_950,
        "the lead law stopped aiming as often: {lead:?}"
    );
    assert_eq!(
        lead.on_target, 1_952,
        "the lead crosshair stopped landing as often: {lead:?}"
    );
    assert_eq!(
        lead.worst_error, 34,
        "the lead law's widest miss moved: {lead:?}"
    );

    // The third law, 【P154a】's: prefer the lowest reachable bomb. Against the board it died at
    // 5,282 (5,283 boundaries), aimed 4,028 times, landed 1,978, missed by at most 52.
    let bombs = domain_ride_with_policy(
        sabotage_domain::shoot_bombs_first,
        sabotage_domain::press_while_steerable,
    );
    assert_eq!(
        bombs.death_frame, 5_282,
        "the domain alone no longer dies where the board died on 【P154a】's bomb law: {bombs:?}"
    );
    assert_eq!(
        bombs.aimed, 4_028,
        "the bomb law stopped aiming as often: {bombs:?}"
    );
    assert_eq!(
        bombs.on_target, 1_978,
        "the bomb law's crosshair stopped landing as often: {bombs:?}"
    );
    assert_eq!(
        bombs.worst_error, 52,
        "the bomb law's widest miss moved: {bombs:?}"
    );

    assert!(
        bombs.death_frame > lead.death_frame && lead.death_frame > lowest.death_frame,
        "the ordering the rides measured on the board reversed: {lowest:?} / {lead:?} / {bombs:?}"
    );
}

/// 【P163b】Three laws × the two trigger rules 【P150a】 bracketed, all ridden with no emulator.
/// Kept `#[ignore]` so the gate pays for two rides rather than six; the six readings are what a
/// ledger entry would quote if a law were chosen on them.
#[test]
#[ignore = "P163b probe"]
fn p163_probe_domain_only_law_matrix() {
    let laws: [(&str, AimLaw); 3] = [
        ("lowest", sabotage_domain::aim_at_nearest_threat),
        ("lead", sabotage_domain::lead_nearest_threat),
        ("bombs", sabotage_domain::shoot_bombs_first),
    ];
    let triggers: [(&str, TriggerLaw); 2] = [
        ("hold", sabotage_domain::press_while_steerable),
        ("clear", sabotage_domain::press_when_chamber_clear),
    ];
    for (lname, law) in laws {
        for (tname, trigger) in triggers {
            let ride = domain_ride_with_policy(law, trigger);
            println!(
                "{lname}/{tname}: death {} aimed {} on_target {}/{} worst {} presses {} score {}",
                ride.death_frame,
                ride.aimed,
                ride.on_target,
                ride.aimed,
                ride.worst_error,
                ride.presses,
                ride.max_score
            );
        }
    }
}

// ── 【P164a】玩家住在域里，板子照跑：长程逐帧差分 ────────────────────────────

/// The port position whose one-shot window makes the 6502's own poll loop leave `count` in `Y`.
///
/// [`paddle_window_for_count`](sabotage_domain::paddle_window_for_count) says which window
/// answers a count (P144a's `11 × count + 5`), and the divide is the bus's
/// [`PADDLE_SCALE`](apple2_machine::bus::PADDLE_SCALE). This is [`port_for_angle`]'s second half,
/// split out because 【P164a】 starts from a count the **domain** chose rather than from an angle
/// the harness translated.
fn port_for_count(count: u8) -> f64 {
    f64::from(sabotage_domain::paddle_window_for_count(count)) / apple2_machine::bus::PADDLE_SCALE
}

/// 【P164a】The 【P147a】 ride to the death frame with the **player inside the domain**.
///
/// The hand and the trigger are the domain's own laws, the readings they take are the domain's
/// own snapshot, and the frame's [`GunInput`](sabotage_domain::machine_shape::GunInput) comes from
/// [`Game::policy_input`] — the function [`Game::tick_with_policy`] uses, called here in two
/// steps only because the board needs the same input before the domain consumes it. The port the
/// 6502 is handed is then the window that count names, so the machine is steered by a number the
/// domain invented.
///
/// Every boundary still asserts what every other ride asserts: `diff_fields` empty and the whole
/// 8,192-byte page byte-identical, the death frame included. What changed is only who decided the
/// input — which is what makes that assertion worth repeating 5,220 times here: an ask the domain
/// invented but the bus could not answer (a count whose window the emulator's one-shot cannot
/// hold) would put the barrel off the ask within a few frames and fail on the spot.
///
/// Frame 0 is the opening seam's, as in [`ride_with_laws_seeded`]: its count is the boot's angle
/// held at the steering port, its press is nothing, and the machine's restored `$42DC/$42DD`
/// still mirror the ports as the late entry found them.
fn ride_with_domain_policy_seeded(rng_seed: u16, aim: AimLaw, trigger: TriggerLaw) -> PolicyRide {
    let first = sabotage_domain::policy_input_for(
        GUN_ANGLE_AT_FIRST_BOUNDARY,
        sabotage_domain::STEERING_PADDLE,
        None,
        false,
    );
    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());
    let mut game = opening_from_press_seeded(
        rng_seed,
        Bcd16::ZERO,
        STEER_CODE,
        [port_count(0.0), port_count(steer_zigzag_port(0))],
        first.paddle_count,
        first.paddle_buttons,
    );
    let mut out = PolicyRide {
        death_frame: 0,
        aimed: 0,
        on_target: 0,
        worst_error: 0,
        presses: 0,
        max_score: 0,
    };
    let mut asked: Option<u8> = None;
    let mut frame = 0u32;
    loop {
        // The boundary the hand reads is the domain's own state — except at frame 0, where the
        // seam already consumed the opening and there is nothing on screen yet.
        let (asking, input) = if frame == 0 {
            (None, first)
        } else {
            let asking = game.snapshot().boundary_sighting().aim_with(aim);
            let pressed = trigger(&game.snapshot().trigger_sight());
            (asking, game.policy_input(asking, pressed))
        };
        m.button_down(0, input.paddle_buttons[0]);
        m.button_down(1, input.paddle_buttons[1]);
        let pc = ride_life_frame_fused(&mut m, port_for_count(input.paddle_count));
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: a policy-driven frame left the domain's page unlike the board's"
        );
        if input.paddle_buttons[0] {
            out.presses += 1;
        }
        if asking.is_some() {
            out.aimed += 1;
        }
        if let Some(wanted) = asked {
            let got = board.current_gun_angle;
            if wanted == got {
                out.on_target += 1;
            }
            out.worst_error = out.worst_error.max(wanted.abs_diff(got));
        }
        asked = asking;
        out.max_score = out.max_score.max(board.score.value());
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the death frame carried something besides the latch"
            );
            out.death_frame = frame;
            break;
        }
        assert!(
            diffs.is_empty(),
            "frame {frame}: the domain's own policy steered the board differently: {diffs:?}"
        );
        frame += 1;
        assert!(
            frame < 20_000,
            "the policy-driven ride stopped dying at all"
        );
    }
    out
}

/// 【P164a】Three ways of riding one law, one answer.
///
/// The same aiming law and trigger rule, ridden three ways: (a) 【P153a】's paired ride, where a
/// harness hand computes a port; (b) this batch's paired ride, where the **domain** computes the
/// input and the harness only turns that count into a window; (c) 【P163b】's ride with no
/// emulator at all. (a)'s numbers are the ones the ledger quotes — death 5,219, aimed 3,950,
/// on_target 1,952, worst 34, measured with a 6502 in the room. That (b) reproduces them means
/// the domain's policy is **executable against the machine**: the count it invents is a count the
/// emulator's paddle one-shot really answers, and the board then plays the same 5,220-boundary
/// life with its page byte-identical at every one of them. That (c) reproduces them means the
/// same life needs no machine to be played.
#[test]
fn p164_the_domains_policy_is_the_same_player_on_the_board_and_off_it() {
    let from_the_domain = ride_with_domain_policy_seeded(
        0,
        sabotage_domain::lead_nearest_threat,
        sabotage_domain::press_while_steerable,
    );
    assert_eq!(
        from_the_domain.death_frame, 5_219,
        "a board steered by the domain's own policy no longer dies where 【P153a】's hand died: {from_the_domain:?}"
    );
    assert_eq!(
        from_the_domain.aimed, 3_950,
        "the policy aimed differently: {from_the_domain:?}"
    );
    assert_eq!(
        from_the_domain.on_target, 1_952,
        "the barrel stopped settling on the domain's ask as often: {from_the_domain:?}"
    );
    assert_eq!(
        from_the_domain.worst_error, 34,
        "the widest miss moved: {from_the_domain:?}"
    );

    // Seed axis: the same claim where no ledger number exists, judged by agreement between the
    // board ride and the emulator-free ride. A drift on any of the six readings would say the
    // domain's count and the bus's answer are no longer the same fact. The pinned numbers under
    // each pair come from the board ride, which asserts `diff_fields` empty plus a byte-identical
    // page at every one of its boundaries — so quoting them quotes the board, not this model.
    for (seed, pinned_death, pinned_readings) in [
        (1u16, SEED_ONE_DEATH_FRAME, SEED_ONE_READINGS),
        (2u16, SEED_TWO_DEATH_FRAME, SEED_TWO_READINGS),
    ] {
        let board = ride_with_domain_policy_seeded(
            seed,
            sabotage_domain::lead_nearest_threat,
            sabotage_domain::press_while_steerable,
        );
        let alone = domain_ride_with_policy_seeded(
            seed,
            sabotage_domain::lead_nearest_threat,
            sabotage_domain::press_while_steerable,
        );
        assert!(
            board.death_frame > 1_000,
            "seed {seed} died too early to be a ride: {board:?}"
        );
        assert_eq!(
            board.death_frame, alone.death_frame,
            "seed {seed}: the same policy dies on a different frame with no 6502 in the room
             (board {board:?}) (domain alone {alone:?})"
        );
        assert_eq!(
            board.aimed, alone.aimed,
            "seed {seed}: the same policy aimed a different number of times off the board
             (board {board:?}) (domain alone {alone:?})"
        );
        assert_eq!(
            board.on_target, alone.on_target,
            "seed {seed}: the barrel settled on the domain's ask a different number of times
             off the board (board {board:?}) (domain alone {alone:?})"
        );
        assert_eq!(
            board.worst_error, alone.worst_error,
            "seed {seed}: the widest miss differs off the board
             (board {board:?}) (domain alone {alone:?})"
        );
        assert_eq!(
            board.presses, alone.presses,
            "seed {seed}: the trigger rule pressed a different number of times off the board
             (board {board:?}) (domain alone {alone:?})"
        );
        assert_eq!(
            board.max_score, alone.max_score,
            "seed {seed}: the ride banked a different score off the board
             (board {board:?}) (domain alone {alone:?})"
        );
        // Pinned as well, so a later change to the domain has to move these on purpose: the six
        // asserts above only say the two rides agree, and both could drift together.
        assert_eq!(
            board.death_frame, pinned_death,
            "seed {seed}'s policy-driven life stopped being the pinned one: {board:?}"
        );
        assert_eq!(
            (
                board.aimed,
                board.on_target,
                board.worst_error,
                board.presses,
                board.max_score
            ),
            pinned_readings,
            "seed {seed}'s policy-driven life stopped being the pinned one: {board:?}"
        );
    }
}

/// 【P164a】The board ride on `rng_seed = 1`, pinned. Where it came from:
/// [`p164_probe_seeded_lives`] rode the board and the emulator-free model side by side on seeds
/// 1–5 and printed both; these are seed 1's board readings, and the two rides agreed on all six
/// readings for every seed that probe ran.
const SEED_ONE_DEATH_FRAME: u32 = 5_072;

/// The same life's other five readings, in the order [`PolicyRide`] declares them.
const SEED_ONE_READINGS: (usize, usize, u8, u32, u16) = (4_064, 1_956, 35, 5_072, 16);

/// 【P164a】The same pair for `rng_seed = 2`.
const SEED_TWO_DEATH_FRAME: u32 = 10_361;

/// The same life's other five readings, in the order [`PolicyRide`] declares them.
const SEED_TWO_READINGS: (usize, usize, u8, u32, u16) = (8_482, 3_947, 36, 10_361, 31);

/// 【P164a】The seed sweep behind the pins: ride each seed twice — once with the board in the
/// room, once with nothing but the domain — and print both readings.
///
/// Ignored because it is a measurement, not a gate: a few board rides at ~4 s each with every
/// boundary still carrying the full `diff_fields` and page compare. It is the answer to "how much
/// of this is only true on the seed the ledger happens to use", and it is where
/// [`SEED_ONE_DEATH_FRAME`] and [`SEED_ONE_READINGS`] were read off.
#[test]
#[ignore = "several board rides; run with --nocapture to read the table"]
fn p164_probe_seeded_lives() {
    for seed in 1u16..=5 {
        let board = ride_with_domain_policy_seeded(
            seed,
            sabotage_domain::lead_nearest_threat,
            sabotage_domain::press_while_steerable,
        );
        let alone = domain_ride_with_policy_seeded(
            seed,
            sabotage_domain::lead_nearest_threat,
            sabotage_domain::press_while_steerable,
        );
        assert_eq!(
            board.death_frame, alone.death_frame,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        assert_eq!(
            board.aimed, alone.aimed,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        assert_eq!(
            board.on_target, alone.on_target,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        assert_eq!(
            board.worst_error, alone.worst_error,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        assert_eq!(
            board.presses, alone.presses,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        assert_eq!(
            board.max_score, alone.max_score,
            "seed {seed} disagrees: board {board:?} / alone {alone:?}"
        );
        println!("seed {seed:2}  board  {board:?}");
        println!("seed {seed:2}  alone  {alone:?}");
    }
}

// ── 【P166a】绘制遍自己的击杀存储：在自然骑行里找它真的跑起来的那一帧 ──────────

/// 【P166a】`$6ADA STA $81` — the store that proves the draw pass' contact branch ran and its
/// scan is about to run. 【P159a】/【P160a】 saw *this* one on a real ride.
const P166_LATCH_STORE: u16 = 0x6ADA;
/// 【P166a】`$6B01 STA $431D,X` — the scan nominated a shell slot and that slot's twin byte pays.
const P166_TWIN_STORE: u16 = 0x6B01;
/// 【P166a】`$6B06 STA $6B51,X` — the draw pass retiring the bomb record on its own authority.
/// ★【P159a】 looked for this in a hand-picked roster of four kill frames and did not find it;
/// ★【P160a】 explained the mechanism (the shell pass tests the bomb's *old* geometry first and
/// owns every overlap both passes could see) but still had no real frame for it. This batch stops
/// guessing frames and searches whole lives for it.
const P166_KILL_STORE: u16 = 0x6B06;

/// What one searched ride found. Frames are deduplicated (a store can run several times in one
/// frame — the scan runs once per pass) and the raw run counts are kept beside them, because
/// 【P160a】's correction was exactly that "执行次数" and "改动次数" are two numbers.
#[derive(Debug, Default)]
struct P166Search {
    /// Boundaries the ride crossed before the restart latch.
    boundaries: u32,
    death_frame: u32,
    latch_frames: Vec<u32>,
    twin_frames: Vec<u32>,
    kill_frames: Vec<u32>,
    latch_runs: u32,
    twin_runs: u32,
    kill_runs: u32,
}

/// Ride one seed to death on 【P154a】's hand (`shoot_bombs_first`, the law that aims at bombs and
/// presses the densest) with the frame stepper told to stop on the draw pass' three stores **as
/// well** as on the frame head, so a nomination can neither be missed nor inferred from a byte
/// that moved.
///
/// Everything else is the paired ride, unchanged and deliberately as expensive: same two laws,
/// same `diff_fields` assert at every boundary, same whole-8,192-byte page compare. A search that
/// rode a different world than the ledger's would find nothing and look like a negative result.
fn p166_search_seeded(rng_seed: u16, fuse: bool) -> P166Search {
    const WATCH_PCS: [u16; 3] = [P166_LATCH_STORE, P166_TWIN_STORE, P166_KILL_STORE];
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };

    let mut found = P166Search::default();
    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());
    // ★The switch this whole batch turns on: `false` runs ROM instructions one at a time, so the
    // pcs below can actually be sat on. With the fused layer **on** they never are — see
    // `p166_a_fused_ride_never_sits_on_the_draw_pass_stores_it_is_searching_for`.
    m.defuse_routines(!fuse);

    let mut game = Option::<Game>::None;
    let mut view = TriggerView {
        gun_under_paddle_control: false,
        shells_in_flight: 0,
    };
    let mut hand_view = HandView {
        frame: 0,
        sight: sabotage_domain::Sighting::new(GUN_ANGLE_AT_FIRST_BOUNDARY),
    };
    let mut frame = 0u32;
    loop {
        let pressed = p156_dense_trigger(view);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let command = p156_bombs_first_hand(&hand_view);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(port_for(num_before, command.port));
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            paddle_buttons: [pressed, pressed],
            ..quiet_input()
        };

        // The frame body, with the three stores added to the stop set. Each stop is followed by
        // exactly one instruction so the same pc cannot stop the ride twice in a row.
        m.set_paddle(0, 0.0);
        m.set_paddle(1, command.port);
        m.step();
        let mut resumes = 0u32;
        let pc = loop {
            assert!(
                m.run_until(
                    |pc| pc == MAIN || pc == KEYLOOP || WATCH_PCS.contains(&pc),
                    400_000
                )
                .is_ok(),
                "seed {rng_seed} frame {frame}: the fused frame body outlived its step budget"
            );
            let stopped = m.cpu.pc;
            if !WATCH_PCS.contains(&stopped) {
                break stopped;
            }
            resumes += 1;
            assert!(
                resumes < 20_000,
                "seed {rng_seed} frame {frame}: stuck on a watched pc"
            );
            let slot = |frames: &mut Vec<u32>| {
                if frames.last() != Some(&frame) {
                    frames.push(frame);
                }
            };
            match stopped {
                P166_LATCH_STORE => {
                    found.latch_runs += 1;
                    slot(&mut found.latch_frames);
                }
                P166_TWIN_STORE => {
                    found.twin_runs += 1;
                    slot(&mut found.twin_frames);
                }
                _ => {
                    found.kill_runs += 1;
                    slot(&mut found.kill_frames);
                }
            }
            m.step();
        };

        let game = game.get_or_insert_with(|| {
            opening_from_press_seeded(
                rng_seed,
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {rng_seed} frame {frame}: the domain's page is not the board's"
        );
        found.boundaries += 1;
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "seed {rng_seed}: frame {frame} carried something besides the latch"
            );
            found.death_frame = frame;
            break;
        }
        assert!(
            diffs.is_empty(),
            "seed {rng_seed} frame {frame}: the rule steered the board differently: {diffs:?}",
        );
        view = TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: board.shells.iter().filter(|s| s.active != 0).count(),
        };
        hand_view = HandView {
            frame: frame + 1,
            sight: board.boundary_sighting(),
        };
        frame += 1;
        assert!(
            frame < 20_000,
            "seed {rng_seed}: the searched ride stopped dying at all"
        );
    }
    found
}

/// 【P166a】probe: search whole lives — not hand-picked kill frames — for the draw pass nominating
/// someone itself.
#[test]
#[ignore = "P166a probe"]
fn p166_probe_search_natural_rides_for_the_draw_pass_kill() {
    for seed in 0..8u16 {
        let found = p166_search_seeded(seed, true);
        let head = |v: &Vec<u32>| -> Vec<u32> { v.iter().copied().take(6).collect() };
        println!(
            "seed {seed:2}  boundaries {:5}  death {:5}  latch $6ADA {:4}次/{}帧  twin $6B01 {:3}次/{}帧  kill $6B06 {:3}次/{}帧",
            found.boundaries,
            found.death_frame,
            found.latch_runs,
            found.latch_frames.len(),
            found.twin_runs,
            found.twin_frames.len(),
            found.kill_runs,
            found.kill_frames.len(),
        );
        if !found.latch_frames.is_empty() {
            println!("             摸墨帧 {:?} ...", head(&found.latch_frames));
        }
        if !found.twin_frames.is_empty() {
            println!(
                "             ★交人帧(twin) {:?} ...",
                head(&found.twin_frames)
            );
        }
        if !found.kill_frames.is_empty() {
            println!(
                "             ★击杀帧($6B06) {:?} ...",
                head(&found.kill_frames)
            );
        }
    }
}

/// 【P166a】probe: the same search with the fused layer **off** — one ROM instruction at a time, so
/// the three stores can actually be sat on. Also the reading that says the unfused search is
/// searching the same world: its death frame must equal the fused ride's.
#[test]
#[ignore = "P166a probe"]
fn p166_probe_search_unfused_for_the_draw_pass_kill() {
    for seed in 0..4u16 {
        let fused = p166_search_seeded(seed, true);
        let started = std::time::Instant::now();
        let unfused = p166_search_seeded(seed, false);
        println!(
            "seed {seed:2}  融合 death {:5} (latch/twin/kill = {}/{}/{})   \
             逐条 death {:5} (latch/twin/kill = {}/{}/{})  耗时 {:.1}s",
            fused.death_frame,
            fused.latch_runs,
            fused.twin_runs,
            fused.kill_runs,
            unfused.death_frame,
            unfused.latch_runs,
            unfused.twin_runs,
            unfused.kill_runs,
            started.elapsed().as_secs_f64(),
        );
        assert_eq!(
            unfused.death_frame, fused.death_frame,
            "seed {seed}: unfusing the read layer changed the world the player died in"
        );
        println!(
            "             摸墨帧($6ADA) {:?} ...",
            unfused
                .latch_frames
                .iter()
                .copied()
                .take(12)
                .collect::<Vec<_>>()
        );
        if !unfused.twin_frames.is_empty() {
            println!(
                "             ★孪生字节被 $6B01 归零的帧 {:?}",
                unfused.twin_frames
            );
        }
        if !unfused.kill_frames.is_empty() {
            println!(
                "             ★绘制遍自己退役炸弹的帧 {:?}",
                unfused.kill_frames
            );
        }
    }
}

/// 【P166a】★A pc-watch on a **fused** ride is not a witness for the pc — it is a witness that the
/// fused layer does not stop there.
///
/// Why this is worth a permanent line and not just a comment: the obvious way to hunt for the
/// draw pass' own kill store (【P159a】's open question, candidate A) is to add its `pc` to the
/// ride's stop set and ride many lives. Done that way it comes back clean — ★**eight whole lives,
/// 63,843 frame boundaries, zero hits on all three stores** (`p166_probe_search_natural_rides_for_the_draw_pass_kill`)
/// — and that "clean" would be read as "$6B06 never runs", which is a **false** negative. The
/// fused layer replaces whole ROM routines with hand-written equivalents, so the individual pcs
/// inside them are never the machine's `pc`; 【P159a】/【P160a】 only ever saw `$6ADA` because
/// `p156_trace_frame_watched` calls `defuse_routines(true)` for the traced frame.
///
/// The two halves below are the trap and its proof, on the same seed and the same law: the fused
/// search reports nothing for the whole life, while the defused trace of one frame inside that
/// life (【P157a】's f5,054, where the draw pass touched page ink) counts the latch store several
/// times. The stores themselves are still unaccounted for — that hunt continues in the unfused
/// probe, and this witness is deliberately about the measuring instrument, not about the answer.
#[test]
fn p166_a_fused_ride_never_sits_on_the_draw_pass_stores_it_is_searching_for() {
    /// 【P154a】's death frame for this ride, restated here so a silent change of law or seed
    /// cannot turn "no hits" into "no bombs at all".
    const DEATH_FRAME: u32 = 5_282;
    /// The frame 【P157a】/【P159a】 traced, inside this same life, where the draw pass' contact
    /// branch really ran.
    const DRAW_CONTACT_FRAME: u32 = 5_054;

    let fused = p166_search_seeded(0, true);
    assert_eq!(
        fused.death_frame, DEATH_FRAME,
        "the searched ride is not 【P154a】's ride, so its silence would mean nothing"
    );
    assert!(
        fused.boundaries > 5_000,
        "a search this short cannot say anything about a store that needs a live bomb and a live shell"
    );
    assert_eq!(
        (fused.latch_runs, fused.twin_runs, fused.kill_runs),
        (0, 0, 0),
        "the fused layer surfaced one of the draw pass' pcs; this witness's premise has changed"
    );

    // The same life, one frame, defused: the latch store is there, several times over.
    let (_trace, scan) = p160_trace_scan(0, DRAW_CONTACT_FRAME);
    assert!(
        scan.latch_stores > 1,
        "f{DRAW_CONTACT_FRAME} should run the latch store more than once (【P160a】's reading)"
    );
    assert!(
        scan.latch_step.is_some(),
        "f{DRAW_CONTACT_FRAME} should raise the contact latch at least once"
    );
}

/// 【P166a】★Candidate A, searched instead of sampled: the draw pass retires a bomb with its own
/// store (`$6B06`) in **no frame of a whole life** — and the pass it loses to is now counted, not
/// assumed.
///
/// 【P159a】 answered this from a roster of four frames (the four retirements 【P154a】's witness
/// happened to pin) and was careful to say so: *"not proven: that no ride anywhere retires a bomb
/// through `$6B06` — one word, one law, this roster of four"*. 【P160a】 supplied the mechanism
/// (the shell pass tests the bomb's *old* geometry first, with a four-row window and a two-byte
/// column tolerance, and owns every overlap both passes could see). What was missing was a search.
///
/// This is one, run instruction by instruction over 【P154a】's whole life: every frame the machine
/// ran, checked for the three draw-pass stores. The numbers it leaves behind are the ledger's:
///
/// * `$6ADA` (contact latch raised, i.e. the draw pass found ink under the sprite it was drawing)
///   ran ★**nine** times in this life — so the branch is not exotic; a life touches page ink many
///   times, and 【P157a】's f5,054 was one of nine, not a curiosity;
/// * `$6B01` (a scanned shell slot pays with its twin byte) ran **zero** times;
/// * `$6B06` (the draw pass retiring the record) ran **zero** times.
///
/// ★The ride is also the fusion check for free: the same laws, same seeded opening, same page
/// asserts, machine unfused — and it dies on the same frame as the fused ride (`5_282`, 【P154a】's
/// number). Defusing the read layer to look at individual instructions does not change the world
/// the player died in; that is what licenses reading the three counts as being about the board.
///
/// Cost, stated plainly: ~14 s for the life (5,283 frames at ~2.6 ms per frame unfused, against
/// ~8 s / ~1.5 ms per frame for the same ride fused — so looking costs about 1.7×, not the order
/// of magnitude one would fear). It buys a searched negative over 5,283 frames where the ledger
/// had a sampled one over four.
///
/// What is **not** proven: that no seed or no law ever lets the draw pass win — the other three
/// searched lives are in [`p166_probe_search_unfused_for_the_draw_pass_kill`] (0 hits there too,
/// over 32,040 boundaries and 80 latch runs together), and a different hand, difficulty 1, or a
/// bomb spawned on top of a live shell remains unsearched; that the scan's three tests are *why*
/// (【P160a】's verdicts cover one frame, not this life); and the standing list — page bytes the
/// erase and draw legs write are still outside the frame's observation set, so no residual in the
/// whole-frame diff closed here.
#[test]
fn the_draw_pass_kill_store_runs_in_no_frame_of_a_whole_life() {
    /// 【P154a】's death frame, from the fused ride. The unfused search below must die here too.
    const DEATH_FRAME: u32 = 5_282;
    /// How often the draw pass touched page ink in this life — pinned so a future change to the
    /// bomb's geometry or to the law that produced this life re-measures the search rather than
    /// silently shrinking it.
    const LATCH_RUNS_THIS_LIFE: u32 = 9;

    let found = p166_search_seeded(0, false);
    assert_eq!(
        found.death_frame, DEATH_FRAME,
        "the unfused ride is not 【P154a】's life, so its counts would be about some other world"
    );
    assert_eq!(
        found.latch_runs, LATCH_RUNS_THIS_LIFE,
        "the number of draw-pass ink contacts in this life moved; re-measure before quoting it"
    );
    assert!(
        found.latch_frames.len() <= found.latch_runs as usize && !found.latch_frames.is_empty(),
        "the latch runs should map onto a few distinct frames, not one long stretch"
    );
    assert!(
        found.twin_frames.is_empty() && found.twin_runs == 0,
        "the draw pass' scan nominated a shell slot ({:?}) — the ordering story needs rewriting",
        found.twin_frames
    );
    assert!(
        found.kill_frames.is_empty() && found.kill_runs == 0,
        "the draw pass retired a bomb itself ({:?}) — candidate A finally has a real frame; \
         trace it and write the ordering down",
        found.kill_frames
    );
}

// ── 【P167a】把页面搬进**帧内**观察集：两条页内改动流，逐条对齐 ────────────────

/// 【P167a】One page byte the **machine** really changed inside one frame, with the `pc` whose
/// store did it.
///
/// The domain's side of this pair is [`sabotage_domain::PageChange`]; this is the board's side, and
/// the two are only comparable because both are *streams* — a boundary snapshot cannot say which
/// of the two arrived first, and the boundary is byte-identical by construction since 【P147a】.
#[derive(Clone, Copy, Debug)]
struct P167MachineWrite {
    /// Zero-based step index inside the traced frame.
    step: u64,
    /// The instruction whose store moved the byte. ★This is only knowable with the read layer
    /// unfused — 【P166a】's witness is the standing warning.
    pc: u16,
    /// Absolute page address.
    addr: u16,
    before: u8,
    after: u8,
}

/// How the two streams of one frame line up. The numbers are the residual this line is asked to
/// shrink, so they are defined in the plainest possible way:
///
/// * [`Self::common_prefix`] — how many changes both sides produced **in the same order** before
///   they first disagree. A model that paints the right pixels in the wrong order scores `0` here
///   and would still be byte-identical at the boundary, which is the gap the metric exists for.
/// * [`Self::missing`] / [`Self::extra`] — multiset differences on the `(addr, after)` pairs, i.e.
///   changes the other side never made at all. These say "a writer is absent/extra"; the prefix
///   says "the writers are ordered differently".
#[derive(Clone, Debug, Default)]
struct P167Alignment {
    machine: usize,
    domain: usize,
    common_prefix: usize,
    missing: usize,
    extra: usize,
    /// Where the two orders first part company, as `(index, machine side, domain side)`.
    first_divergence: Option<(usize, String, String)>,
}

/// Compare the two streams on the projection `(addr, after)`.
///
/// `before` is deliberately not part of the key: it is implied by the previous change to the same
/// address, so comparing it again would double-count one divergence. What the projection *cannot*
/// see is a side that reads the page and writes the same value back — that is why the domain's
/// recorder refuses to log `before == after` at all (its own unit witness pins that).
fn p167_align(
    machine: &[P167MachineWrite],
    domain: &[sabotage_domain::PageChange],
) -> P167Alignment {
    let key_machine = |w: &P167MachineWrite| (w.addr, w.after);
    let key_domain = |c: &sabotage_domain::PageChange| (c.addr, c.after);
    let mut out = P167Alignment {
        machine: machine.len(),
        domain: domain.len(),
        ..Default::default()
    };
    while out.common_prefix < machine.len()
        && out.common_prefix < domain.len()
        && key_machine(&machine[out.common_prefix]) == key_domain(&domain[out.common_prefix])
    {
        out.common_prefix += 1;
    }
    if out.common_prefix < machine.len() || out.common_prefix < domain.len() {
        let i = out.common_prefix;
        let m = machine.get(i).map_or_else(String::new, |w| {
            format!("${:04X}<-${:02X}", w.addr, w.after)
        });
        let d = domain.get(i).map_or_else(String::new, |c| {
            format!("${:04X}<-${:02X}", c.addr, c.after)
        });
        out.first_divergence = Some((i, m, d));
    }
    let mut left: std::collections::BTreeMap<(u16, u8), i32> = Default::default();
    for w in &machine[out.common_prefix..] {
        *left.entry(key_machine(w)).or_default() += 1;
    }
    for c in &domain[out.common_prefix..] {
        *left.entry(key_domain(c)).or_default() -= 1;
    }
    for (_, n) in left {
        if n > 0 {
            out.missing += n as usize;
        } else {
            out.extra += (-n) as usize;
        }
    }
    out
}

/// Both in-frame streams for one frame of 【P154a】's ride: the board's page writes (unfused, so
/// every `STA` is its own step) and the domain's own page-change stream for the same tick.
///
/// Both sides start from the **same boundary state** — [`p156_ride_to_boundary`] hands over the
/// parked machine and the domain beside it — and the domain's tick is the ordinary
/// [`Game::tick`], not a hand-call of individual passes: the point of the end state is that the
/// domain runs the frame itself, so the comparison is only worth anything if nothing outside it
/// decided what order to run anything in.
fn p167_frame_streams(
    rng_seed: u16,
    stop_frame: u32,
) -> (Vec<P167MachineWrite>, Vec<sabotage_domain::PageChange>) {
    let (mut m, mut game, command, _pressed, input, frame) = p156_ride_to_boundary(
        rng_seed,
        stop_frame,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(frame, stop_frame);
    assert_eq!(m.cpu.pc, MAIN, "the ride is not sitting on the frame head");

    // ── the board's stream ────────────────────────────────────────────────────
    m.set_paddle(0, 0.0);
    m.set_paddle(1, command.port);
    let fused_before = m.defuse_routines(true);
    assert!(!fused_before, "the ride parks with the fused layer on");
    let size = sabotage_domain::HIRES_PAGE_SIZE;
    let mut previous = [0u8; 8192];
    assert_eq!(size, previous.len());
    previous.copy_from_slice(&page_of(&m));
    let mut machine: Vec<P167MachineWrite> = Vec::new();
    let mut steps = 0u64;
    loop {
        let pc = m.cpu.pc;
        m.step();
        steps += 1;
        let now = page_of(&m);
        for (index, (&was, &is)) in previous.iter().zip(now.iter()).enumerate() {
            if was != is {
                machine.push(P167MachineWrite {
                    step: steps - 1,
                    pc,
                    addr: sabotage_domain::HIRES_PAGE_BASE + index as u16,
                    before: was,
                    after: is,
                });
            }
        }
        previous.copy_from_slice(&now);
        assert!(steps < 2_000_000, "no frame boundary after {steps} steps");
        if m.cpu.pc == MAIN || m.cpu.pc == KEYLOOP {
            break;
        }
    }
    m.defuse_routines(fused_before);

    // ── the domain's stream, same boundary, one ordinary tick ─────────────────
    game.arm_page_change_log();
    game.tick(input.paddle_count, input.paddle_buttons);
    let domain = game.page().page_changes().to_vec();

    // The boundary law still holds after both streams, or the two sides were not tracing the same
    // frame at all — and this is also the reading that says the residual is about *order*, not
    // about content.
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "frame {stop_frame}: the boundary page diverged, so this is not one frame's two streams"
    );
    (machine, domain)
}

/// 【P167a】probe: how much of the board's in-frame page timeline does the domain reproduce?
#[test]
#[ignore = "P167a probe"]
fn p167_probe_compare_the_two_inframe_page_streams() {
    /// Frames worth asking: an early quiet frame, 【P157a】's shell-ate-first frame, the draw
    /// contact frame, and the two later retirements.
    const FRAMES: [u32; 5] = [1_000, 4_966, 5_054, 5_117, 5_183];
    /// Which frame to also dump entry by entry around its first divergence.
    const DUMP_FROM: Option<u32> = None;
    const DUMP_BACK: usize = 2;
    const DUMP_LEN: usize = 34;
    for frame in FRAMES {
        let (machine, domain) = p167_frame_streams(0, frame);
        let hit = p167_align(&machine, &domain);
        println!(
            "f{frame:5}  机器改动 {:5}  域改动 {:5}  同序前缀 {:5}  域缺 {:5}  域多 {:5}",
            hit.machine, hit.domain, hit.common_prefix, hit.missing, hit.extra
        );
        if let Some((i, m, d)) = &hit.first_divergence {
            println!("             第一处分岔 @ {i}: 机器 {m} / 域 {d}");
            if let Some(w) = machine.get(*i) {
                println!(
                    "               机器那一步：步 {:6} pc {:04X}  ${:04X} {:02X}->{:02X}",
                    w.step, w.pc, w.addr, w.before, w.after
                );
            }
            if let Some(c) = domain.get(*i) {
                println!(
                    "               域那一步：   {} 写 ${:04X} {:02X}->{:02X}",
                    c.writer.name(),
                    c.addr,
                    c.before,
                    c.after
                );
            }
        }
        if DUMP_FROM == Some(frame) {
            let start = hit.common_prefix.saturating_sub(DUMP_BACK);
            println!("             ── 机器流 {start}.. ──");
            for w in machine.iter().skip(start).take(DUMP_LEN) {
                println!(
                    "               {:04X}  ${:04X} {:02X}->{:02X}",
                    w.pc, w.addr, w.before, w.after
                );
            }
            println!("             ── 域流 {start}.. ──");
            for c in domain.iter().skip(start).take(DUMP_LEN) {
                println!(
                    "               {:<10} ${:04X} {:02X}->{:02X}",
                    c.writer.name(),
                    c.addr,
                    c.before,
                    c.after
                );
            }
        }
        let mut by_pc: std::collections::BTreeMap<u16, usize> = Default::default();
        for w in machine.iter().skip(hit.common_prefix) {
            *by_pc.entry(w.pc).or_default() += 1;
        }
        if !by_pc.is_empty() {
            let top: Vec<(u16, usize)> =
                by_pc.iter().rev().take(6).map(|(k, v)| (*k, *v)).collect();
            println!("             未对齐的机器写手按 pc：{top:?}");
        }
        let mut by_writer: std::collections::BTreeMap<&'static str, usize> = Default::default();
        for c in domain.iter().skip(hit.common_prefix) {
            *by_writer.entry(c.writer.name()).or_default() += 1;
        }
        if !by_writer.is_empty() {
            println!("             未对齐的域写手按名字：{by_writer:?}");
        }
    }
}

/// 【P167a】witness · 一帧的页面时间线被**按序**复现。
///
/// 证了什么：帧 4,966 里机器一共动了 212 笔页面字节，域在同一条边界状态上跑**一次普通
/// [`sabotage_domain::Game::tick`]** 也动了 212 笔，而且两侧的前 212 笔逐笔同地址同字节 ——
/// 也就是说这一帧的**帧内顺序**被完整复现了，不再只是"边界终页相同"。
///
/// 没证什么：只测了这一帧、这一个种子（`rng_seed = 0`）。另一帧（5,054）仍有顺序残差，见
/// 另一帧（5,054）当时仍有顺序残差，那条证人写在 `the_frame_that_carried_the_inframe_order_residual_now_replays_in_full`
/// 里（【P168a】已把那一帧接进全序）；跨帧的顺序、以及其他种子尚未纳入。
#[test]
fn the_domain_replays_one_frames_page_writes_in_the_boards_order() {
    let (machine, domain) = p167_frame_streams(0, 4_966);
    let hit = p167_align(&machine, &domain);
    assert!(
        hit.machine >= 200,
        "this frame must actually carry page work, or the assertion below is vacuous: {}",
        hit.machine
    );
    assert_eq!(
        hit.machine, hit.domain,
        "both sides must move the same number of page bytes; first divergence {:?}",
        hit.first_divergence
    );
    assert_eq!(
        hit.missing, 0,
        "the domain never makes a page write the board skipped"
    );
    assert_eq!(
        hit.extra, 0,
        "the board never makes a page write the domain skipped"
    );
    assert_eq!(
        hit.common_prefix, hit.machine,
        "frame 4,966's whole in-frame page timeline should agree in order; first divergence {:?}",
        hit.first_divergence
    );
    assert!(
        hit.first_divergence.is_none(),
        "an ordered replay has no place to part company: {:?}",
        hit.first_divergence
    );
}

/// 【P167a】找到了残差、【P168a】把它清零的那一帧：帧 5,054 现在也**全序**。
///
/// 证了什么：这一帧两侧各 258 笔页面改动，同序前缀 = 258 = 全长度，域缺 0／域多 0，且没有
/// 任何一处可分岔。【P167a】量它的时候同序前缀停在 **240**，剩下 18 笔机器侧的 pc 全是
/// `$6C43`／`$6C4A`／`$6C51`（各 6 次）、域侧写手名全是 `gun-base`——也就是**枪座底座**：
/// 机器 `$6C33 ldx #$AE` 起、`$6C54 dex` / `$6C56 cpx #$A9` / `$6C58 bcs` 沿六行**向下**走，
/// 第一笔落 `$3AE2`（行 `$AE`）；域原先从行 `$A9` 向上走，第一笔落 `$26E2`。六行 18 笔的
/// **集合与终页完全相同**（XOR 可交换），所以边界整页对账永远看不见这个方向差，只有帧内
/// 页面改动流能看见。域侧的方向由
/// 域侧的方向由域内单元证人 `screen.rs` 的
/// `the_gun_base_pass_walks_the_pedestal_downward_from_the_row_it_starts_on` 单独钉住。
///
/// 没证什么：仍只有种子 0 的这一帧与 f4,966 那一帧；跨帧顺序、其他种子、其他关卡阶段都没测
/// （五帧全序的读数是探针跑的，见台账）。这条证人**只在顺序重新出错时**失败：如果哪天底座
/// 又改成向上走，或帧里另一处写手的顺序动了，`first_divergence` 会指出是哪一笔。
#[test]
fn the_frame_that_carried_the_inframe_order_residual_now_replays_in_full() {
    let (machine, domain) = p167_frame_streams(0, 5_054);
    let hit = p167_align(&machine, &domain);
    assert!(
        hit.machine >= 250,
        "this frame carried 258 page writes in 【P167a】; a much smaller number means the ride \
         no longer reaches it: {}",
        hit.machine
    );
    assert_eq!(
        hit.machine, hit.domain,
        "same frame, same number of page writes expected on both sides"
    );
    assert_eq!(
        hit.missing, 0,
        "the domain never makes a page write the board skipped"
    );
    assert_eq!(
        hit.extra, 0,
        "the board never makes a page write the domain skipped"
    );
    assert_eq!(
        hit.common_prefix, hit.machine,
        "f5,054 was 【P167a】's residual frame (240/258) and 【P168a】 closed it: the pedestal \
         walk must stay downward from GUN_BASE_WALK_START_ROW; first divergence {:?}",
        hit.first_divergence
    );
    assert!(
        hit.first_divergence.is_none(),
        "an ordered replay has no place to part company: {:?}",
        hit.first_divergence
    );
}

// ── 【P169a】一次骑行、抽帧追踪：把"帧内全序"从五帧抽样推成整条命的量具 ──────────

/// What one traced frame of 【P169a】's sweep said. Kept as data rather than as asserts inside the
/// rider so a witness can pick its own threshold and a probe can print the whole table.
#[derive(Clone, Debug)]
struct P169FrameVerdict {
    /// The frame's own number, in 【P156a】's numbering (the ride's `frame`).
    frame: u32,
    machine: usize,
    domain: usize,
    common_prefix: usize,
    missing: usize,
    extra: usize,
    first_divergence: Option<(usize, String, String)>,
    /// 【P170a】How many readings the board's shell probe took in this frame — one per
    /// `and ($76),Y` its step loop ran.
    probe_reads: usize,
    /// Of those, how many were taken **after this frame's last page change**: those are
    /// the readings a once-per-frame feed cannot get wrong, and the complement is the
    /// part of the stream that only an in-frame feed can answer.
    reads_after_the_last_write: usize,
    /// The board's fold over every reading's place in this frame's write stream.
    machine_read_fold: u32,
    /// The domain's fold of the same stream, taken inside its own probe.
    domain_read_fold: u32,
    /// Readings the domain's own shell routine folded for this frame.
    domain_probe_calls: u32,
    /// 【P170a】The first reading whose **place** differs: `(which reading, the board's
    /// position, the domain's)`, once both sides counted the same number of readings.
    first_read_gap: Option<(usize, u32, u32)>,
    /// 【P170a】Readings the domain's per-frame window had no room for
    /// (`sabotage_domain::READ_LOG_CAPACITY`): the stream continued past it.
    domain_read_overflow: u32,
    /// 【P171a】How many times the board ran `jsr $534D` in this frame — every fragment
    /// slot the `$52EE` scan reached, whether or not anyone read the answer.
    gate_calls: usize,
    /// Of those, the calls whose slot is live enough for the answer to be read (`$86`
    /// ≥ 3 — the machine tests that floor right **after** the gate, and
    /// `crate::updates` short-circuits on it **before** asking, so this is the subset
    /// the domain can be asked about at all).
    gate_live_calls: usize,
    /// Of the live calls, how many were answered **after this frame's last page
    /// change** — the ones a once-per-frame feed cannot get wrong.
    gate_live_after_the_last_write: usize,
    /// The board's fold over the live calls' places in this frame's write stream.
    machine_gate_fold: u32,
    /// Gate calls the domain's own `$5460` entry folded for this frame.
    domain_gate_calls: u32,
    /// The domain's fold of the same position stream, taken inside its own gate.
    domain_gate_fold: u32,
    /// 【P171a】The first live call whose **place** differs: `(which call, the board's
    /// position, the domain's)`, once both sides counted the same number of calls.
    first_gate_gap: Option<(usize, u32, u32)>,
    /// 【P171a】Live calls the domain's per-frame window had no room for.
    domain_gate_overflow: u32,
    /// 【P172a】How many `$4C8E` para readings the board took in this frame — one per
    /// gated store of every draw leg that ran, whether or not the byte read back lit.
    para_reads: usize,
    /// Of those, how many were taken **after this frame's last page change**.
    para_reads_after_the_last_write: usize,
    /// The board's fold over the para readings' places in this frame's write stream.
    machine_para_fold: u32,
    /// Readings the domain's own para draw leg folded for this frame.
    domain_para_calls: u32,
    /// The domain's fold of the same position stream, taken inside its own merge.
    domain_para_fold: u32,
    /// 【P172a】The first reading whose **place** differs: `(which reading, the board's
    /// position, the domain's)`, once both sides counted the same number of readings.
    first_para_gap: Option<(usize, u32, u32)>,
    /// 【P172a】Readings the domain's per-frame para window had no room for.
    domain_para_overflow: u32,
    /// 【P173a】How many bomb merge passes the board reached in this frame — one arrival
    /// at [`BOMB_MERGE_ENTRY_PC`] each, erase pass and draw pass alike.
    bomb_arrivals: usize,
    /// Of those, how many arrived **after this frame's last page change**. A pass is
    /// normally followed straight away by its own eight merges, so an arrival here is one
    /// whose merge left no byte of the page different — see
    /// [`P169FrameVerdict::bombs_inside_the_writes`].
    bomb_arrivals_after_the_last_write: usize,
    /// 【P173a】Of this frame's arrivals, how many came with `$7F` **set** — the armed
    /// draw passes. Kept as a count so a witness can say the flag column is not vacuous:
    /// a sample of only erase passes, or only draws, proves the flag comparison with one
    /// value out of two.
    bomb_arrivals_armed: usize,
    /// Arrivals the domain's own bomb drawer pushed into its per-frame window.
    domain_bomb_arrivals: u32,
    /// 【P173a】The first arrival whose **place** differs: `(which arrival, the board's
    /// position, the domain's)`, once both sides counted the same number of arrivals.
    first_bomb_gap: Option<(usize, u32, u32)>,
    /// 【P173a】Arrivals the domain's per-frame window had no room for.
    domain_bomb_overflow: u32,
    /// 【P173a】Whether the two sides also agree on **which** pass each arrival is: the
    /// board reads `$7F` at the merge body's entry, the domain keeps its own pass flag on
    /// every [`sabotage_domain::BombDrawArrival`】. Only as strong as the arrival log —
    /// see [`sabotage_domain::BOMB_DRAW_LOG_CAPACITY`], which a real bomb frame cannot
    /// reach, so the witness below pins the log's overflow at zero rather than trusting it.
    bomb_pass_flags_match: bool,
    /// 【P174a】How many speaker bursts the board spent in this frame — runs of
    /// `$C030` reads folded out of [`SPEAKER_CLICK_PC`]/[`ROTOR_CLICK_PC`] samples by
    /// [`p174_machine_runs`]. A silent frame has none, which is why the witness that uses
    /// this also requires a burst count.
    sound_runs: usize,
    /// Of those, how many arrived **after this frame's last page change** — normally none,
    /// since both strobing instructions sit above a routine that paints (call A precedes
    /// the shell segment, the rotor sits at the flier pass's tail, call B precedes the
    /// shrapnel scan), so a burst at the tail of the frame says the model ran a sound
    /// segment the board ran somewhere else.
    sound_runs_after_the_last_write: usize,
    /// Total `$C030` reads the board spent this frame.
    sound_strobes: usize,
    /// Bursts the domain's own frame stamped into its window — all three of them,
    /// including the silent ones the board never reads the speaker for.
    domain_sound_arrivals: usize,
    /// Reads the domain's three bursts account for, summed.
    domain_sound_strobes: u32,
    /// 【P174a】The first burst whose **place** differs: `(which burst, the board's
    /// position, the domain's)`, once both sides counted the same number of sounding
    /// bursts.
    first_sound_gap: Option<(usize, u32, u32)>,
    /// 【P174a】Whether the two sides agree on the bursts' **shape**: same count, same
    /// owner (`$6360` rotor versus a `make_sounds` entry, which the domain names and the
    /// board shows by pc), and the same number of reads in each.
    sound_shape_match: bool,
    /// 【P174a】Bursts the domain's per-frame window had no room for
    /// (`sabotage_domain::SOUND_ARRIVAL_CAPACITY`).
    domain_sound_overflow: u32,
    /// 【P174a】When this frame both sounded and asked the `$5460` gate: the pair
    /// `(the last burst's position, the first live gate call's position)`.
    ///
    /// The cross-axis half of the claim. The two numbers come from **different** observers
    /// on the same axis, so the ordering between them — every `make_sounds` entry and the
    /// rotor delay sit above the shrapnel scan in `do_updates` (`$4138`, `$6360`, `$4280`
    /// against `$52EE`) — is a fact about the frame's order that neither side's own stream
    /// can state. `None` when either side asked nothing.
    sounds_gate_pair: Option<(u32, u32)>,
}

impl P169FrameVerdict {
    /// True when this frame's two page streams agreed **entry for entry**.
    fn fully_ordered(&self) -> bool {
        self.machine == self.domain
            && self.missing == 0
            && self.extra == 0
            && self.common_prefix == self.machine
            && self.first_divergence.is_none()
    }

    /// 【P170a】True when both sides counted the same readings **and** placed every one
    /// of them between the same two page changes of the frame.
    ///
    /// A frame whose probe never ran passes trivially — which is why the witnesses that
    /// use it also require a reading count, and one of them requires a reading taken
    /// *inside* the frame's writes rather than after all of them.
    fn reads_in_place(&self) -> bool {
        self.probe_reads == self.domain_probe_calls as usize
            && self.machine_read_fold == self.domain_read_fold
            && self.first_read_gap.is_none()
    }

    /// How many of this frame's readings were taken while the page was still being
    /// painted — the ones a boundary feed has no claim on.
    fn reads_inside_the_writes(&self) -> usize {
        self.probe_reads - self.reads_after_the_last_write
    }

    /// 【P171a】True when both sides counted the same **live** gate calls and answered
    /// every one of them between the same two page changes of the frame.
    ///
    /// Trivial for a frame whose shrapnel segment asked nothing, so the witnesses that
    /// use it also require a call count.
    fn gates_in_place(&self) -> bool {
        self.gate_live_calls == self.domain_gate_calls as usize
            && self.machine_gate_fold == self.domain_gate_fold
            && self.first_gate_gap.is_none()
    }

    /// How many of this frame's live gate calls were answered while the page was still
    /// being painted.
    fn gates_inside_the_writes(&self) -> usize {
        self.gate_live_calls - self.gate_live_after_the_last_write
    }

    /// 【P172a】True when both sides counted the same para readings and placed every one
    /// of them between the same two page changes of the frame.
    ///
    /// Trivial for a frame that drew no paratrooper, so the witnesses that use it also
    /// require a reading count. Unlike the gate's stream, this one needs no live/dead
    /// split: the domain folds a position for every gated reading exactly as the machine
    /// takes it.
    fn paras_in_place(&self) -> bool {
        self.para_reads == self.domain_para_calls as usize
            && self.machine_para_fold == self.domain_para_fold
            && self.first_para_gap.is_none()
    }

    /// How many of this frame's para readings were taken while the page was still being
    /// painted — including the ones painted **by their own pass**, which is what makes
    /// this stream different from the two read-only ones.
    fn paras_inside_the_writes(&self) -> usize {
        self.para_reads - self.para_reads_after_the_last_write
    }

    /// 【P173a】True when both sides ran the same number of bomb passes, arrived at each
    /// one between the same two page changes of the frame, and agreed on which pass it was.
    ///
    /// Trivial for a frame whose bomb records are all dead, so the witness that uses it
    /// also requires an arrival count. No live/dead subset is needed here, unlike
    /// 【P171a】's gate: 【P78b】 already proved the two sides *issue* the same sequence of
    /// passes, and this batch re-measures that count per frame while it places them.
    fn bombs_in_place(&self) -> bool {
        self.bomb_arrivals == self.domain_bomb_arrivals as usize
            && self.first_bomb_gap.is_none()
            && self.bomb_pass_flags_match
    }

    /// How many of this frame's bomb arrivals came while the page was still being painted
    /// — including those painted by the **earlier passes of the same bomb segment**, which
    /// is why a later record's arrival is not at the end of the frame.
    fn bombs_inside_the_writes(&self) -> usize {
        self.bomb_arrivals - self.bomb_arrivals_after_the_last_write
    }

    /// 【P174a】True when both sides counted the same bursts, owned by the same routines,
    /// spending the same number of speaker reads, and placed each one between the same two
    /// page changes of the frame.
    ///
    /// Trivial for a silent frame — which the frame body can be on all three legs at once
    /// (`$6CD7` clear, `$42D5` clear, `$6429` zero) — so the witness that uses it also
    /// requires a burst count and a count of bursts taken **inside** the frame's writes.
    fn sounds_in_place(&self) -> bool {
        self.sound_shape_match
            && self.first_sound_gap.is_none()
            && self.sound_strobes == self.domain_sound_strobes as usize
    }

    /// How many of this frame's bursts landed while the page was still being painted —
    /// the whole claim of 【P174a】, since a burst after the last write is a fact a
    /// once-per-frame feed could never get wrong and therefore proves nothing.
    fn sounds_inside_the_writes(&self) -> usize {
        self.sound_runs - self.sound_runs_after_the_last_write
    }

    /// The probe's table row.
    fn describe(&self) -> String {
        let tail = match &self.first_divergence {
            None => String::new(),
            Some((i, m, d)) => format!("  分岔@{i}: 机器 {m} / 域 {d}"),
        };
        let row = format!(
            "f{:>5}  机器 {:>5}  域 {:>5}  同序前缀 {:>5}  域缺 {:>3}  域多 {:>3}{}",
            self.frame,
            self.machine,
            self.domain,
            self.common_prefix,
            self.missing,
            self.extra,
            tail
        );
        format!(
            "{row}  读 {:>4}/{:<4}  画中有读 {:>4}  读位 {}",
            self.probe_reads,
            self.domain_probe_calls,
            self.reads_inside_the_writes(),
            if self.reads_in_place() { "同" } else { "异" },
        ) + &self.first_read_gap.map_or(String::new(), |(i, b, d)| {
            format!("  首异@{i}: 板上 {b} / 域 {d}")
        }) + &format!(
            "  闸 {}/{}(跳 {})  画中有闸 {:>3}  闸位 {}",
            self.domain_gate_calls,
            self.gate_live_calls,
            self.gate_calls - self.gate_live_calls,
            self.gates_inside_the_writes(),
            if self.gates_in_place() { "同" } else { "异" },
        ) + &self.first_gate_gap.map_or(String::new(), |(i, b, d)| {
            format!("  闸首异@{i}: 板上 {b} / 域 {d}")
        }) + &format!(
            "  伞 {}/{}  画中有伞 {:>3}  伞位 {}",
            self.domain_para_calls,
            self.para_reads,
            self.paras_inside_the_writes(),
            if self.paras_in_place() { "同" } else { "异" },
        ) + &self.first_para_gap.map_or(String::new(), |(i, b, d)| {
            format!("  伞首异@{i}: 板上 {b} / 域 {d}")
        }) + &format!(
            "  弹 {}/{}  画中有弹 {:>3}  弹位 {}",
            self.bomb_arrivals,
            self.domain_bomb_arrivals,
            self.bombs_inside_the_writes(),
            if self.bombs_in_place() { "同" } else { "异" },
        ) + &self.first_bomb_gap.map_or(String::new(), |(i, b, d)| {
            format!("  弹首异@{i}: 板上 {b} / 域 {d}")
        }) + &format!(
            "  声 {}/{}段  读 {:>3}  画中有声 {:>2}  声位 {}",
            self.domain_sound_strobes,
            self.sound_runs,
            self.sound_strobes,
            self.sounds_inside_the_writes(),
            if self.sounds_in_place() { "同" } else { "异" },
        ) + &self.first_sound_gap.map_or(String::new(), |(i, b, d)| {
            format!("  声首异@{i}: 板上 {b} / 域 {d}")
        })
    }
}

/// Ride one whole life on the domain's own counts (【P154a】's hand and trigger, the same ride
/// [`p156_ride_to_boundary`] rides) and compare the two in-frame page streams on **every**
/// `trace_every`-th frame of it, without re-riding between them.
///
/// Why this exists instead of N calls to [`p167_frame_streams`]: that helper rides from the boot
/// to the frame it is asked about, so every frame sampled pays for the ride up to it. Here the
/// ride runs once with the fused read layer on — cheap, ~1.5 ms a frame — and only the sampled
/// frames pay for unfused, instruction-by-instruction stepping plus the per-step page diff.
/// 【P166a】 measured the unfused penalty at 1.7× for a whole ride, so sampling every 250th frame
/// costs a few seconds on top of one ride rather than ~9 s per frame.
///
/// The sampled frames are the **only** thing done differently: the frames in between ride exactly
/// as the boundary witnesses ride them, and every boundary keeps its `diff_fields` assert plus
/// its whole-page byte assert. The death frame is **not** traced — the ride stops there and the
/// domain never ticks it (that frame's diff is legitimately non-empty: `awaits_key`), so the
/// sweep covers frames below the death frame only.
/// `and ($76),Y` at the shell probe's gate — the instruction whose answer the domain's
/// [`sabotage_domain::Screen::shell_probe_pixel`] reproduces, and therefore the moment
/// this frame's page readings are taken.
const SHELL_PROBE_AND_PC: u16 = 0x5F70;
/// `$76:$77`, the zero-page pointer the page-reading instructions resolve through — the
/// shell probe's `and ($76),Y` and the para drawer's `lda ($76),Y` share it, so the two
/// position streams resolve their addresses the same way.
const SCREEN_POINTER_ZP_LO: usize = 0x0076;
/// The high half of the same pointer.
const SCREEN_POINTER_ZP_HI: usize = 0x0077;

/// `$4C98`/`$4CAE`/`$4CC4`/`$4CDA`: the four `LDA ($76),Y` inside
/// `DrawParaBody_DrawAndCheck` (`$4C8E`), the para drawer's **draw** leg — the moments
/// 【P172a】's para position stream is taken at.
///
/// ★Not the `$4C9C`/`$4CB2`/`$4CC8`/`$4CDE` `jsr $4CE6` that follows each of them: that
/// call is guarded by `BEQ` and runs only when the byte read back lit (【P91a】: two
/// openings in 26,016 readings), while the domain folds a position for **every** gated
/// reading. Sampling the `jsr` would compare one stream against another stream — the same
/// class of mistake 【P171a】 recorded for the shrapnel gate's return address, this time
/// one instruction earlier.
///
/// ★Also not the erase leg's four `LDA ($76),Y` (`$4C54`/`$4C65`/`$4C76`/`$4C87`): the
/// machine reads the page there too, but `$4C4A` never compares the answer, and
/// [`sabotage_domain::Screen::para_sprite_pass`] (the erase entry) folds nothing.
const PARA_DRAW_LEG_READ_PCS: [u16; 4] = [0x4C98, 0x4CAE, 0x4CC4, 0x4CDA];

/// `$6A87` — `draw_bomb`, the bomb drawer's merge body, which `update_bombs` calls twice per
/// live record: `$69F4` with `$7F` clear to erase where the record was drawn last frame,
/// `$6A0F` with `$7F` set to draw where it stands now. 【P173a】's arrival stream is sampled
/// on that entry instruction.
///
/// ★The callee's entry, not the two `jsr $6A87` sites: 【P171a】's law says to stand on the
/// instruction that does the thing, and the merge body is the thing the domain's drawer is
/// called for. It also keeps the count the board's own — every arrival at the merge body,
/// whoever issued it — which is the very quantity [`crate::domain_leg_arrival_tests`]
/// already compares one-for-one against the domain's passes on its own defused ride.
///
/// The first instruction there is `$6A87 LDA #$04`, so the step this loop notices stored
/// nothing into the page: the write vector's length at that moment is exactly what the
/// domain pushes when it hands the pass to its own merge — after everything the frame did
/// before this pass, before any of this pass's eight stores.
const BOMB_MERGE_ENTRY_PC: u16 = crate::domain_leg_arrival_tests::MERGE_ENTRY;
/// `$7F` — the pass indicator the caller keeps: clear on the erase pass, set on the draw
/// pass (`$6A01 inc $7F`). Read at the entry, where nothing of this pass has run yet.
const BOMB_PASS_ARM_ZP: usize = 0x007f;

/// `$6CBE LDA $C030` — the one instruction inside `make_sounds`' `$6CBA` step loop that
/// touches the speaker: `LDA $79 / BEQ $6CC1 / LDA $C030`, so a silent voice byte reads
/// **nothing** and a live one reads nine (`$6CB8 LDX #$09` with `DEX`/`BNE` tested after
/// the decrement). Both of the frame's `make_sounds` entries (`$4138` and `$4280`) run
/// this same instruction, which is why the two calls are told apart by the order their
/// runs appear in, not by the pc.
///
/// The read itself stores no page byte — `LDA` on a soft switch — so every strobe of a
/// burst carries the **same** position on the write axis, and a burst is one run.
const SPEAKER_CLICK_PC: u16 = 0x6CBE;
/// `$6360 BIT $C030` — the rotor delay's busy-wait at the tail of the `$628A` flier pass:
/// `LDA #$23 / SEC / SBC $6429 / TAY` then `BIT $C030; NOP; DEY; BNE`, so it strobes
/// `$23 - $6429` times in a row and reaches the instruction **not at all** when the word
/// is zero (`$6357 BEQ $6367`). This is the only strobing instruction in the game outside
/// `make_sounds`, and the only one whose burst lands *between* page writes rather than in
/// a routine that touches no byte of the page — which is what makes it the interesting
/// case for 【P174a】's axis.
const ROTOR_CLICK_PC: u16 = 0x6360;

/// The board's fold of 【P170a】's read-position stream, in the order the readings were
/// taken: each entry is `(page changes this frame had already taken, page address)`.
fn p169_machine_read_fold(reads: &[(u32, u16)]) -> u32 {
    let mut fold = 0u32;
    for &(writes_before_read, addr) in reads {
        fold = sabotage_domain::shell_probe_position_fold(fold, addr, writes_before_read);
    }
    fold
}

/// `$534A JSR $5460` inside `update_shrapnel` — the gate call whose answer the domain's
/// [`sabotage_domain::Screen::shrapnel_gate`] reproduces. The gate only reads, so the
/// moment this call is taken **is** the moment of every reading it makes: nothing between
/// the `jsr` and the `rts` can store.
///
/// ★Not `$534D`, which is its **return address** (`$534D BCS $5362`) and the address the
/// 【P80a】 harness names for the same boundary: by the time that instruction is reached,
/// `TestShrapnelColl` has already had `X` for its own scanning, so sampling there asks the
/// right question about the wrong row. This batch found that out the hard way — the first
/// version captured at `$534D` and every frame reported a row of 10 against the domain's
/// varying rows, while the columns and the positions matched exactly.
const SHRAPNEL_GATE_CALL_PC: u16 = 0x534A;
/// `$85`: the fragment slot the segment is holding when it reaches that call.
const SHRAPNEL_SLOT_ZP: usize = 0x0085;
/// `$5896`: the fourteen fragment status bytes, indexed by that slot.
const SHRAPNEL_STATUS_TABLE: u16 = 0x5896;
/// The status floor under which the answer is thrown away: `$5354 CMP #$03`. The machine
/// tests it **after** the gate, `crate::updates` **before** asking it, so the two sides
/// ask different numbers of questions and only this subset is comparable.
const SHRAPNEL_LIVE_STATUS_FLOOR: u8 = 3;

/// The board's fold of 【P171a】's gate-position stream: `(place in the frame, row,
/// column, whether anyone reads the answer)`, in the order the calls ran. Dead slots are
/// folded out because the domain never asks them — see [`SHRAPNEL_LIVE_STATUS_FLOOR`].
fn p171_machine_gate_fold(calls: &[(u32, u8, u8, bool)]) -> u32 {
    let mut fold = 0u32;
    for &(writes_before_read, row, col, live) in calls {
        if live {
            fold = sabotage_domain::gate_probe_position_fold(fold, row, col, writes_before_read);
        }
    }
    fold
}

/// The board's fold of 【P172a】's para-position stream: `(place in the frame, page
/// address)`, in the order the draw legs read. Every gated reading is folded, lit or
/// dark, because that is what the domain's own merge folds.
fn p172_machine_para_fold(reads: &[(u32, u16)]) -> u32 {
    let mut fold = 0u32;
    for &(writes_before_read, addr) in reads {
        fold = sabotage_domain::para_probe_position_fold(fold, addr, writes_before_read);
    }
    fold
}

/// 【P174a】One speaker burst the traced frame spent: who spent it and where it landed on
/// the frame's page-write axis.
///
/// ★Why a run rather than one entry per read: both strobing instructions sit inside a
/// busy-wait (`$6CBA`'s nine steps, `$6360`'s `$23 - $6429` steps) and neither stores a
/// byte of the page, so all the reads of one burst carry the same position. Keeping the
/// nine reads as nine entries would compare a **loop count** the domain does not model as a
/// list; keeping the burst as one entry compares the two things that are modelled — which
/// routine, and where in the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct P174MachineRun {
    /// `true` = the `$6360` rotor delay, `false` = a `make_sounds` entry at `$6CBE`.
    rotor: bool,
    /// Page changes this frame had already taken when the burst arrived.
    position: u32,
    /// How many `$C030` reads the burst spent.
    strobes: u32,
}

/// Group 【P174a】's `(position, pc)` strobe samples into bursts: consecutive samples that
/// share both their position and their instruction.
///
/// Consecutive is the right word, not "same": two bursts of the same instruction at the
/// same position would mean the frame entered the routine twice with no page paint in
/// between, which the `do_updates`/`$4138` separation rules out — and if it ever happened
/// the grouping below would merge them and the run **count** comparison would report it,
/// rather than quietly agreeing.
fn p174_machine_runs(samples: &[(u32, u16)]) -> Vec<P174MachineRun> {
    let mut runs: Vec<P174MachineRun> = Vec::new();
    for &(position, pc) in samples {
        let rotor = pc == ROTOR_CLICK_PC;
        match runs.last_mut() {
            Some(last) if last.rotor == rotor && last.position == position => last.strobes += 1,
            _ => runs.push(P174MachineRun {
                rotor,
                position,
                strobes: 1,
            }),
        }
    }
    runs
}

fn p169_ride_tracing_frames(
    rng_seed: u16,
    trace_every: u32,
    max_frames: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> (u32, Vec<P169FrameVerdict>) {
    p169_ride_tracing_frames_from(rng_seed, trace_every, 0, max_frames, hand, rule)
}

/// 【P173a】the same ride, with the sampling window pushed back to `trace_from`.
///
/// ★Why this exists: a stride that is right for one segment of the game is wrong for
/// another. One frame in 250 is the right stride for the shell segment, which runs on
/// nearly every frame of the life; it is the wrong stride for the bomb segment, because
/// on seed 0 the first live bomb record appears on **f4,922** (【P154a】) and the life ends
/// on f5,282 — 360 frames of a 5,282-frame ride, which a 1-in-250 stride crosses at most
/// twice, and both of those frames can still land between two drops and show nothing. So
/// the bomb witness samples densely **inside** the window where the drawer can be live at
/// all, and says so in its own constants rather than reporting an empty sample.
fn p169_ride_tracing_frames_from(
    rng_seed: u16,
    trace_every: u32,
    trace_from: u32,
    max_frames: u32,
    hand: impl Fn(&HandView) -> Command,
    rule: impl Fn(TriggerView) -> bool,
) -> (u32, Vec<P169FrameVerdict>) {
    let count_of = |pos: f64| {
        let window = (pos * apple2_machine::bus::PADDLE_SCALE).floor() as u32;
        read_paddle_count_in_window(window)
    };
    let port_for = |num: u8, pos: f64| if num == 1 { pos } else { 0.0 };
    let page_window = (sabotage_domain::HIRES_PAGE_BASE as usize)
        ..(sabotage_domain::HIRES_PAGE_BASE as usize + sabotage_domain::HIRES_PAGE_SIZE);

    let mut m = booted_machine_seeded(0, rng_seed);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());

    let mut game = Option::<Game>::None;
    let mut view = TriggerView {
        gun_under_paddle_control: false,
        shells_in_flight: 0,
    };
    let mut hand_view = HandView {
        frame: 0,
        sight: sabotage_domain::Sighting::new(GUN_ANGLE_AT_FIRST_BOUNDARY),
    };
    let mut previous = [0u8; sabotage_domain::HIRES_PAGE_SIZE];
    let mut verdicts: Vec<P169FrameVerdict> = Vec::new();
    let mut frame = 0u32;
    loop {
        assert!(
            frame < max_frames,
            "the ride ran past its {max_frames}-frame cap"
        );
        let pressed = rule(view);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let command = hand(&hand_view);
        let num_before = game.as_ref().map_or(1, |g| g.snapshot().paddle_num);
        let count = count_of(port_for(num_before, command.port));
        let input = sabotage_domain::machine_shape::GunInput {
            paddle_count: count,
            paddle_buttons: [pressed, pressed],
            ..quiet_input()
        };

        // Only a sampled frame pays for the unfused layer, and only for that frame's body.
        let trace = frame >= trace_from
            && frame > 0
            && trace_every > 0
            && frame.is_multiple_of(trace_every);
        let fused_before = m.defuse_routines(trace);
        m.set_paddle(0, 0.0);
        m.set_paddle(1, command.port);
        let mut machine: Vec<P167MachineWrite> = Vec::new();
        // 【P170a】This frame's shell-probe readings as `(page changes taken before the
        // reading, page address read)`, in the order the board took them.
        let mut probe_reads: Vec<(u32, u16)> = Vec::new();
        // 【P171a】This frame's `$5460` gate calls as `(page changes taken before the
        // call, row, column, live)`, in the order the board made them.
        let mut gate_calls: Vec<(u32, u8, u8, bool)> = Vec::new();
        // 【P172a】This frame's `$4C8E` para readings as `(page changes taken before the
        // reading, page address read)`, in the order the board took them.
        let mut para_reads: Vec<(u32, u16)> = Vec::new();
        // 【P173a】This frame's bomb merge passes as `(page changes taken before the pass
        // arrived, whether the caller armed it)`, in the order the board ran them.
        let mut bomb_passes: Vec<(u32, bool)> = Vec::new();
        // 【P174a】This frame's `$C030` reads as `(page changes taken before the read, the
        // pc that read it)`, in the order the board took them — folded into bursts by
        // [`p174_machine_runs`].
        let mut strobe_reads: Vec<(u32, u16)> = Vec::new();
        let pc = if trace {
            previous.copy_from_slice(&m.ram()[page_window.clone()]);
            let mut steps = 0u64;
            loop {
                let step_pc = m.cpu.pc;
                m.step();
                steps += 1;
                let now = &m.ram()[page_window.clone()];
                // The early-out is the whole cost of this instrument. `now != previous` on two
                // byte slices is one `memcmp`, which stays fast in the unoptimized test profile;
                // the byte-by-byte scan below then only runs on the handful of steps per frame
                // that really stored into the page. Without that split, the same sweep costs
                // 87.7 s of debug-mode byte comparison for 21 frames instead of a couple.
                if now != previous {
                    for (index, (&was, &is)) in previous.iter().zip(now.iter()).enumerate() {
                        if was != is {
                            machine.push(P167MachineWrite {
                                step: steps - 1,
                                pc: step_pc,
                                addr: sabotage_domain::HIRES_PAGE_BASE + index as u16,
                                before: was,
                                after: is,
                            });
                        }
                    }
                    previous.copy_from_slice(now);
                }
                if step_pc == SHRAPNEL_GATE_CALL_PC {
                    // `X` is the window's row and `Y` its column — the same two the
                    // domain hands `shrapnel_gate` — and the `jsr` itself modified
                    // neither, so they still describe the window being asked about.
                    let ram = m.ram();
                    let slot = ram[SHRAPNEL_SLOT_ZP];
                    let status =
                        ram[usize::from(SHRAPNEL_STATUS_TABLE.wrapping_add(u16::from(slot)))];
                    gate_calls.push((
                        machine.len() as u32,
                        m.cpu.x,
                        m.cpu.y,
                        status >= SHRAPNEL_LIVE_STATUS_FLOOR,
                    ));
                }
                if PARA_DRAW_LEG_READ_PCS.contains(&step_pc) {
                    // The reading is over and its store has not run yet — the `LDA` is
                    // the first of the draw leg's three-instruction sequence, so `Y` and
                    // `$76:$77` still hold the byte's address and the page diff above
                    // has counted exactly the writes that came before this reading,
                    // including the earlier stores of the same pass.
                    let ram = m.ram();
                    let pointer = u16::from(ram[SCREEN_POINTER_ZP_LO])
                        | (u16::from(ram[SCREEN_POINTER_ZP_HI]) << 8);
                    para_reads.push((
                        machine.len() as u32,
                        pointer.wrapping_add(u16::from(m.cpu.y)),
                    ));
                }
                if step_pc == BOMB_MERGE_ENTRY_PC {
                    // The merge body's entry: `LDA #$04`, no store — so the write stream
                    // above has counted exactly what the frame did **before** this pass, and
                    // `$7F` still says which of the record's two passes the caller armed.
                    bomb_passes.push((machine.len() as u32, m.ram()[BOMB_PASS_ARM_ZP] != 0));
                }
                if SPEAKER_CLICK_PC == step_pc || ROTOR_CLICK_PC == step_pc {
                    // The read is over and touched no page byte — a soft switch is not RAM —
                    // so the write stream above still holds exactly the paint that came
                    // before this burst, which is the position the domain stamps at its own
                    // sound call sites.
                    strobe_reads.push((machine.len() as u32, step_pc));
                }
                if step_pc == SHELL_PROBE_AND_PC {
                    // The reading is over: `Y` and `$76:$77` still hold what the `AND`
                    // resolved, and the diff above has already counted every page change
                    // this step made — so the vector's length *is* the reading's place in
                    // the frame.
                    let ram = m.ram();
                    let pointer = u16::from(ram[SCREEN_POINTER_ZP_LO])
                        | (u16::from(ram[SCREEN_POINTER_ZP_HI]) << 8);
                    probe_reads.push((
                        machine.len() as u32,
                        pointer.wrapping_add(u16::from(m.cpu.y)),
                    ));
                }
                assert!(
                    steps < 400_000,
                    "frame {frame}: no frame boundary in {steps} steps"
                );
                if m.cpu.pc == MAIN || m.cpu.pc == KEYLOOP {
                    break;
                }
            }
            m.cpu.pc
        } else {
            ride_life_frame_fused(&mut m, command.port)
        };
        m.defuse_routines(fused_before);
        if pc == KEYLOOP {
            // The life ended here: the ride stops before the domain ticks it, exactly as every
            // other ride in this file stops, so the death frame keeps no verdict.
            return (frame, verdicts);
        }

        let game = game.get_or_insert_with(|| {
            opening_from_press_seeded(
                rng_seed,
                Bcd16::ZERO,
                STEER_CODE,
                [count_of(0.0), count_of(steer_zigzag_port(0))],
                input.paddle_count,
                input.paddle_buttons,
            )
        });
        if frame > 0 {
            if trace {
                game.arm_page_change_log();
                // Both observers are per-frame: the page-change window is cleared by
                // `Screen::begin_frame` inside the tick, and the probe stream is not, so
                // it is reset here instead. Arming only for a traced frame keeps the
                // untraced frames free of a digest per reading.
                game.arm_shell_probe();
                game.reset_shell_probe();
                // 【P171a】the gate's position stream rides the same traced frames: the
                // page-change window is what both position streams count against.
                game.arm_gate_probe();
                game.reset_gate_probe();
                // 【P172a】and the para leg rides them too: its readings interleave with
                // its own pass's stores, so they need the same per-frame write window.
                game.arm_para_gate_probe();
                game.reset_para_gate_probe();
                // 【P173a】and so does the bomb drawer's arrival stream. This observer needs
                // no `reset`: its position window is cleared by `Screen::begin_frame` inside
                // the tick like the page-change window is. What is *not* per-frame is the
                // capped arrival log it shares with 【P78b】, so that is cleared by hand.
                game.arm_bomb_draw_log();
                game.clear_bomb_draw_log();
                // 【P174a】and the speaker joins the same axis: the window is cleared by
                // `Screen::begin_frame` inside the tick like the other four, so this needs
                // no reset of its own. ★Both windows again — a burst's position counts this
                // frame's page changes, which is what `arm_page_change_log` above feeds.
                game.arm_sound_arrivals();
            }
            game.tick(input.paddle_count, input.paddle_buttons);
        }
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the sweeping ride steered the board differently: {diffs:?}",
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        if trace {
            let domain = game.page().page_changes().to_vec();
            let hit = p167_align(&machine, &domain);
            let probe = game.page().shell_probe();
            let reads = game.shell_read_positions();
            let writes = machine.len() as u32;
            let after = probe_reads
                .iter()
                .filter(|&&(seen, _)| seen == writes)
                .count();
            let board_positions: Vec<u32> = probe_reads.iter().map(|&(seen, _)| seen).collect();
            let gate = game.page().gate_probe();
            let gate_window = game.gate_read_positions();
            let gate_live_positions: Vec<u32> = gate_calls
                .iter()
                .filter(|call| call.3)
                .map(|call| call.0)
                .collect();
            let first_gate_gap = if gate_live_positions.len() == gate_window.positions().len() {
                gate_live_positions
                    .iter()
                    .zip(gate_window.positions())
                    .enumerate()
                    .find(|(_, (&board, &here))| board != here)
                    .map(|(index, (&board, &here))| (index, board, here))
            } else {
                None
            };
            let para = game.page().para_gate_probe();
            let para_window = game.para_read_positions();
            let para_positions: Vec<u32> = para_reads.iter().map(|&(seen, _)| seen).collect();
            let first_para_gap = if para_positions.len() == para_window.positions().len() {
                para_positions
                    .iter()
                    .zip(para_window.positions())
                    .enumerate()
                    .find(|(_, (&board, &here))| board != here)
                    .map(|(index, (&board, &here))| (index, board, here))
            } else {
                None
            };
            let bomb_window = game.bomb_arrival_positions();
            let bomb_positions: Vec<u32> = bomb_passes.iter().map(|&(seen, _)| seen).collect();
            let first_bomb_gap = if bomb_positions.len() == bomb_window.positions().len() {
                bomb_positions
                    .iter()
                    .zip(bomb_window.positions())
                    .enumerate()
                    .find(|(_, (&board, &here))| board != here)
                    .map(|(index, (&board, &here))| (index, board, here))
            } else {
                None
            };
            // The pass flags ride the log rather than the window: the window keeps a place
            // per arrival, the log keeps what kind of pass each was. A real bomb frame
            // holds at most two records × two passes, which is exactly the log's capacity,
            // so the flag comparison is total — and the witness asserts the overflow at 0
            // instead of assuming it.
            let bomb_log = game.bomb_draw_log();
            // 【P174a】The speaker's place on the same axis. The domain stamps all three of
            // the frame's bursts — call A, the rotor delay, call B — including the ones its
            // own gates leave silent, while the board only produces a burst when it actually
            // reads `$C030`. So the shape comparison runs over the **sounding** subset, and
            // the totals compare all three: `sound_strobes == domain_sound_strobes` is the
            // statement that the silent ones really are silent on both sides.
            let sound_window = game.sound_arrivals();
            let board_runs = p174_machine_runs(&strobe_reads);
            let domain_runs: Vec<sabotage_domain::SoundArrival> = sound_window
                .arrivals()
                .iter()
                .copied()
                .filter(|arrival| arrival.strobes > 0)
                .collect();
            let sound_shape_match = board_runs.len() == domain_runs.len()
                && board_runs.iter().zip(&domain_runs).all(|(board, domain)| {
                    board.rotor == (domain.site == sabotage_domain::SoundSite::Rotor)
                        && board.strobes == u32::from(domain.strobes)
                });
            let sounds_gate_pair = if board_runs.is_empty() || gate_live_positions.is_empty() {
                None
            } else {
                let last_run = board_runs
                    .iter()
                    .map(|run| run.position)
                    .max()
                    .unwrap_or_default();
                let first_gate = *gate_live_positions
                    .iter()
                    .min()
                    .unwrap_or_else(|| unreachable!("a non-empty live-gate list has a minimum"));
                Some((last_run, first_gate))
            };
            let first_sound_gap = if board_runs.len() == domain_runs.len() {
                board_runs
                    .iter()
                    .zip(&domain_runs)
                    .enumerate()
                    .find(|(_, (board, domain))| board.position != domain.position)
                    .map(|(index, (board, domain))| (index, board.position, domain.position))
            } else {
                None
            };
            let bomb_pass_flags_match = bomb_log.overflow() == 0
                && bomb_log.arrivals().len() == bomb_passes.len()
                && bomb_log
                    .arrivals()
                    .iter()
                    .zip(&bomb_passes)
                    .all(|(arrival, &(_, armed))| arrival.arm == armed);
            let first_read_gap = if board_positions.len() == reads.positions().len() {
                board_positions
                    .iter()
                    .zip(reads.positions())
                    .enumerate()
                    .find(|(_, (&board, &here))| board != here)
                    .map(|(index, (&board, &here))| (index, board, here))
            } else {
                None
            };
            verdicts.push(P169FrameVerdict {
                probe_reads: probe_reads.len(),
                reads_after_the_last_write: after,
                machine_read_fold: p169_machine_read_fold(&probe_reads),
                domain_read_fold: probe.position_fold,
                domain_probe_calls: probe.calls,
                first_read_gap,
                domain_read_overflow: reads.overflow(),
                gate_calls: gate_calls.len(),
                gate_live_calls: gate_live_positions.len(),
                gate_live_after_the_last_write: gate_calls
                    .iter()
                    .filter(|&&(seen, _, _, live)| live && seen == writes)
                    .count(),
                machine_gate_fold: p171_machine_gate_fold(&gate_calls),
                domain_gate_calls: gate.calls,
                domain_gate_fold: gate.position_fold,
                first_gate_gap,
                domain_gate_overflow: gate_window.overflow(),
                para_reads: para_reads.len(),
                para_reads_after_the_last_write: para_reads
                    .iter()
                    .filter(|&&(seen, _)| seen == writes)
                    .count(),
                machine_para_fold: p172_machine_para_fold(&para_reads),
                domain_para_calls: para.calls,
                domain_para_fold: para.position_fold,
                first_para_gap,
                domain_para_overflow: para_window.overflow(),
                bomb_arrivals: bomb_passes.len(),
                bomb_arrivals_armed: bomb_passes.iter().filter(|&&(_, armed)| armed).count(),
                bomb_arrivals_after_the_last_write: bomb_passes
                    .iter()
                    .filter(|&&(seen, _)| seen == writes)
                    .count(),
                domain_bomb_arrivals: bomb_window.positions().len() as u32,
                first_bomb_gap,
                domain_bomb_overflow: bomb_window.overflow(),
                bomb_pass_flags_match,
                sound_runs: board_runs.len(),
                sound_runs_after_the_last_write: board_runs
                    .iter()
                    .filter(|run| run.position == writes)
                    .count(),
                sound_strobes: strobe_reads.len(),
                domain_sound_arrivals: sound_window.arrivals().len(),
                domain_sound_strobes: sound_window
                    .arrivals()
                    .iter()
                    .map(|arrival| u32::from(arrival.strobes))
                    .sum(),
                first_sound_gap,
                sound_shape_match,
                domain_sound_overflow: sound_window.overflow(),
                sounds_gate_pair,
                frame,
                machine: hit.machine,
                domain: hit.domain,
                common_prefix: hit.common_prefix,
                missing: hit.missing,
                extra: hit.extra,
                first_divergence: hit.first_divergence,
            });
            // 【P170a】Back to the cheap ride: the fold costs the domain a page digest per
            // reading, and only the frame being compared is worth one. Arming again below
            // re-reads the same page from the top of its own frame, so the sampled frames
            // never miss a reading.
            game.disarm_shell_probe();
            game.disarm_gate_probe();
            game.disarm_para_gate_probe();
            game.disarm_bomb_draw_log();
            game.disarm_bomb_draw_log();
            game.disarm_sound_arrivals();
        }
        let census = board.shells.iter().filter(|s| s.active != 0).count();
        view = TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: census,
        };
        hand_view = HandView {
            frame: frame + 1,
            sight: board.boundary_sighting(),
        };
        frame += 1;
    }
}

/// 【P169a】probe: the whole-life sampled sweep, printed frame by frame.
#[test]
#[ignore = "P169a probe"]
fn p169_probe_sampled_sweep_of_one_life() {
    /// One frame in this many gets the unfused trace. Every 250th of a ~5.3 k-frame life is 21
    /// frames, which costs a few seconds on top of one ride.
    const TRACE_EVERY: u32 = 250;
    let started = std::time::Instant::now();
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    for v in &verdicts {
        println!("{}", v.describe());
    }
    let bad: Vec<&P169FrameVerdict> = verdicts.iter().filter(|v| !v.fully_ordered()).collect();
    let total: usize = verdicts.iter().map(|v| v.machine).sum();
    println!(
        "抽样扫命：每 {TRACE_EVERY} 帧一追｜死亡帧 {death}｜追踪 {}/{} 帧｜页面改动合计 {total} 笔｜\
         非全序 {} 帧｜用时 {:.1} s",
        verdicts.len(),
        death,
        bad.len(),
        started.elapsed().as_secs_f64()
    );
    for v in &bad {
        println!("  不全序：{}", v.describe());
    }
}
/// 【P169a】witness · 一次骑行、每 250 帧抽追一帧：**一条命上均匀取样的 21 帧全序**。
///
/// 证了什么：死亡帧 5,282 之前（【P154a】V4 那条命——同一条律、同一个种子 `rng_seed = 0`），第
/// 250／500／…／5,250 共 **21** 帧的帧内页面改动流**逐笔同序全等**，合计 **2,342** 笔，
/// 域缺 0／域多 0。也就是说"帧内全序"不再是【P167a】/【P168a】那五帧挑出来的读数，而是在一条
/// **5,282 帧的命上均匀取样**都成立；这 21 帧里页面改动最多的一帧 281 笔（f1,750）、最少 0 笔
/// （f5,250，那一帧本来就不画页面）。
///
/// 代价：整条骑行一次跑完，只对抽中的帧解除融合层逐条追踪 —— 6.5 s，比【P168a】那两条逐帧证人
/// （各约 10 s，每次都要重新骑到那一帧）更便宜却覆盖十倍。
///
/// 没证什么：**死亡帧本身不追**（那一帧域的 diff 合法非空 —— `awaits_key`，骑行与【P147a】
/// 起的所有骑行一样停在那里）；未抽中的那 5,260 帧的帧内顺序没有证人（全量逐帧扫的量具已备好，
/// 见 [`p169_probe_every_frame_sweep_of_one_life`] 的代价）；其他种子、难度 1、开局之外的关卡
/// 阶段都未测。`total >= 2_000` 是**防空转下限**而不是钉桩：它只保证这一批真的对过两千笔页面
/// 改动，谁把抽样改空就会先撞上它。
#[test]
fn sampled_frames_across_a_whole_life_replay_their_page_writes_in_order() {
    /// One frame in this many gets the unfused trace.
    const TRACE_EVERY: u32 = 250;
    /// 【P154a】V4 / 【P164a】seed 0: the life this sweep is asked to ride.
    const DEATH_FRAME: u32 = 5_282;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(
        death, DEATH_FRAME,
        "the sweep has to ride the life the pins in this file rode, or the sample set is a \
         different world"
    );
    assert_eq!(
        verdicts.len(),
        (DEATH_FRAME / TRACE_EVERY) as usize,
        "one verdict per sampled frame below the death frame"
    );
    let total: usize = verdicts.iter().map(|v| v.machine).sum();
    assert!(
        total >= 2_000,
        "anti-vacuity floor: this sample carried {total} page writes in 【P169a】, so a much \
         smaller number means the sweep stopped comparing something"
    );
    for verdict in &verdicts {
        assert!(
            verdict.fully_ordered(),
            "frame {} is not an ordered replay of the board's page timeline: {}",
            verdict.frame,
            verdict.describe()
        );
    }
}

/// 【P170a】The same sweep, asked the question the **write** stream cannot answer: each
/// frame's page readings fall **between the same page writes on both sides**.
///
/// 【P169a】proved the two sides paint a frame's page in one identical order. That still
/// leaves the frame's *reads* loose: [`sabotage_domain::shell_probe_fold`] keys on the page
/// a reading was answered from, and because every paint here is an XOR, a frame can be
/// repainted in another order and land byte-identical — so two sides can answer the same
/// readings from equal pages while the readings sit at different points of the frame.
/// 【P167a】caught exactly that for writes (the flier) and 【P168a】 again (the gun base).
///
/// This witness closes it for the shell probe's `$5F70` gates: for every sampled frame of
/// one life, each side counted the same readings, and each reading had the same number of
/// page changes behind it. The two anti-vacuity floors say the sample is real: hundreds of
/// readings, and **every one of them taken while the frame was still painting** — a
/// reading after the frame's last write is one a once-per-frame feed could not get wrong,
/// and this ride has none of those.
#[test]
fn sampled_frames_place_their_page_reads_between_the_same_page_writes() {
    /// One frame in this many gets the unfused trace and the read timeline.
    const TRACE_EVERY: u32 = 250;
    /// 【P154a】V4 / 【P164a】seed 0: the same life 【P169a】swept.
    const DEATH_FRAME: u32 = 5_282;
    /// Readings across the sampled frames: 【P170a】 measured 813; a sample an order of
    /// magnitude smaller means the comparison stopped covering the probe.
    const READ_FLOOR: usize = 700;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(death, DEATH_FRAME, "the read sweep must ride the same life");
    let reads: usize = verdicts.iter().map(|v| v.probe_reads).sum();
    let inside: usize = verdicts.iter().map(|v| v.reads_inside_the_writes()).sum();
    println!(
        "读位扫命：追踪 {} 帧｜读 {} 笔｜画中读 {} 笔",
        verdicts.len(),
        reads,
        inside
    );
    assert!(
        reads >= READ_FLOOR,
        "anti-vacuity floor: 【P170a】 counted {READ_FLOOR} readings in this sample, got {reads}"
    );
    assert_eq!(
        inside,
        reads,
        "every reading of these frames was taken before the frame's last page change; an          interior reading is the only kind the claim is about"
    );
    for verdict in &verdicts {
        assert_eq!(
            verdict.domain_read_overflow, 0,
            "frame {}: the domain's per-frame read window overflowed, so its stream is              truncated and the comparison below is partial",
            verdict.frame
        );
        assert!(
            verdict.reads_in_place(),
            "frame {}: a page reading was answered from a page the board had not painted              that far yet, or had painted further: {}",
            verdict.frame,
            verdict.describe()
        );
    }
}

/// 【P171a】The gate axis of the same sweep: each frame's `$5460` gate calls are answered
/// **between the same page writes on both sides**.
///
/// 【P80a】settled *which page* this gate reads, by digesting the machine's RAM at the call
/// and comparing that stream against the stream the domain folded inside
/// [`sabotage_domain::Screen::shrapnel_gate`]. Equal folds there mean equal pages under
/// equal questions in equal order — and, as 【P170a】 showed for the shell, they still
/// cannot say **where in the frame** each question was asked, because every shrapnel store
/// is an `eor`, `eor` commutes, and the gate reads ten bytes at once: a side that
/// repainted the frame in another order ends on the identical page and every call digests
/// the same value.
///
/// This closes that gap for this gate: for every sampled frame of one life, both sides
/// counted the same live calls, and each call had the same number of page changes behind
/// it. The two sides' *question counts* differ by design and that is part of what is
/// pinned: the machine asks all fourteen slots because `$5354 CMP #$03` throws the answer
/// away afterwards, while `crate::updates` short-circuits on that same floor before
/// asking — so only the live subset is comparable, and it is compared in full.
#[test]
fn sampled_frames_place_their_gate_calls_between_the_same_page_writes() {
    /// One frame in this many gets the unfused trace and the gate timeline.
    const TRACE_EVERY: u32 = 250;
    /// 【P154a】V4 / 【P164a】seed 0: the same life 【P169a】swept.
    const DEATH_FRAME: u32 = 5_282;
    /// The `$52EE` scan's slot count: every traced frame reached all of them, live or not.
    const SHRAPNEL_SCAN_SLOTS: usize = 14;
    /// Live gate calls across the sampled frames: 【P171a】 measured 67 over these 21
    /// frames; a sample much smaller means the comparison stopped covering the gate.
    const LIVE_GATE_FLOOR: usize = 60;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(death, DEATH_FRAME, "the gate sweep must ride the same life");
    let asked: usize = verdicts.iter().map(|v| v.gate_calls).sum();
    let live: usize = verdicts.iter().map(|v| v.gate_live_calls).sum();
    let inside: usize = verdicts.iter().map(|v| v.gates_inside_the_writes()).sum();
    println!(
        "闸位扫命：追踪 {} 帧｜闸 {} 次｜其中活 {} 次（答完就丢 {} 次）｜画中闸 {} 次",
        verdicts.len(),
        asked,
        live,
        asked - live,
        inside
    );
    assert_eq!(
        asked,
        verdicts.len() * SHRAPNEL_SCAN_SLOTS,
        "every traced frame ran the whole fourteen-slot scan — the gate is asked per slot,          not per live fragment, which is why the two sides' question counts differ"
    );
    assert!(
        live >= LIVE_GATE_FLOOR,
        "anti-vacuity floor: 【P171a】 counted {LIVE_GATE_FLOOR} live gate calls in this          sample, got {live}"
    );
    assert_eq!(
        inside,
        live,
        "every live gate call was answered before the frame's last page change; a call          after the last write is one a once-per-frame feed could not get wrong"
    );
    for verdict in &verdicts {
        assert_eq!(
            verdict.domain_gate_overflow,
            0,
            "frame {}: the domain's per-frame gate window overflowed, so its stream is              truncated and the comparison below is partial",
            verdict.frame
        );
        assert!(
            verdict.gates_in_place(),
            "frame {}: a gate was answered from a page the board had not painted that far              yet, or had painted further: {}",
            verdict.frame,
            verdict.describe()
        );
    }
}

/// 【P172a】The para axis of the same sweep: each frame's `$4C8E` readings are taken
/// **between the same page writes on both sides** — the third and last of the frame's
/// page-reading axes, and the only one whose readings are not a single moment.
///
/// 【P91a】settled *which page* these gates read, by digesting the machine's RAM at each
/// gated store and comparing that stream against what the domain folded inside
/// [`sabotage_domain::Screen::para_sprite_pass_probed`]. As with the shell (【P170a】) and
/// the shrapnel gate (【P171a】), equal folds there still cannot say **where in the frame**
/// each reading was taken: a para pass is pure `eor`, `eor` commutes, and the four
/// readings interleave with that same pass's stores.
///
/// This closes that gap, and it is a stronger claim than the two earlier axes made: a
/// para reading is taken **between two stores of its own merge** — after the pass's head
/// rows, after this record's earlier tail stores, and immediately before the store it
/// gates. So every reading is interior by construction, and the sample below shows it.
///
/// ★The sample is thin on this life, and that is measured rather than hidden: paras are
/// drawn rarely on seed 0's ride, so 21 sampled frames hold **8** readings in 2 frames.
/// The population is measured by [`p169_probe_every_frame_sweep_of_one_life`], which
/// prints the para totals for all 5,281 frames of the life.
#[test]
fn sampled_frames_place_their_para_readings_between_the_same_page_writes() {
    /// One frame in this many gets the unfused trace and the para timeline.
    const TRACE_EVERY: u32 = 250;
    /// 【P154a】V4 / 【P164a】seed 0: the same life 【P169a】swept.
    const DEATH_FRAME: u32 = 5_282;
    /// Para readings across the sampled frames: 【P172a】 measured 8 (two frames that
    /// drew a paratrooper, four readings each). Zero would mean the sampling had stopped
    /// reaching the para segment at all.
    const PARA_READ_FLOOR: usize = 8;
    /// One gated pass of one record: four readings, and this batch's whole claim is that
    /// the four land in four different spots of the frame.
    const PARA_GATED_STORES: usize = sabotage_domain::PARA_PROBE_STORES;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(death, DEATH_FRAME, "the para sweep must ride the same life");
    let reads: usize = verdicts.iter().map(|v| v.para_reads).sum();
    let inside: usize = verdicts.iter().map(|v| v.paras_inside_the_writes()).sum();
    let frames_with_paras = verdicts.iter().filter(|v| v.para_reads > 0).count();
    println!(
        "伞位扫命：追踪 {} 帧｜其中 {} 帧画过伞兵｜伞读 {} 笔｜画中读 {} 笔",
        verdicts.len(),
        frames_with_paras,
        reads,
        inside
    );
    assert!(
        reads >= PARA_READ_FLOOR,
        "anti-vacuity floor: 【P172a】 counted {PARA_READ_FLOOR} para readings in this \
         sample, got {reads}"
    );
    assert!(
        verdicts.iter().any(|v| v.para_reads == PARA_GATED_STORES),
        "at least one sampled frame drew a whole para record whose pass contributed {PARA_GATED_STORES} positions — otherwise this witness never saw a merge interleave"
    );
    assert_eq!(
        inside, reads,
        "every para reading was taken before the frame's last page change — the store it \
         gates always follows it; a reading after the last write means its own store landed \
         off the page or the sampling moved"
    );
    for verdict in &verdicts {
        assert_eq!(
            verdict.domain_para_overflow, 0,
            "frame {}: the domain's per-frame para window overflowed, so its stream is \
             truncated and the comparison below is partial",
            verdict.frame
        );
        assert!(
            verdict.paras_in_place(),
            "frame {}: a para reading was taken from a page the board had not painted that \
             far yet, or had painted further: {}",
            verdict.frame,
            verdict.describe()
        );
    }
}

/// 【P173a】**炸弹的每一次到达落在帧内哪一格，两侧同格**——把【P170a】/【P171a】/【P172a】
/// 那条位置流接到最后一条读页轴上：`$6A87` 的融合遍。
///
/// 前三条轴问的是"这一**笔**读页读在第几格"。这条轴问的是"这一**遍**到达在第几格"，因为
/// 炸弹遍与那三条不同：它读的就是它马上就要 XOR 的那八个字节，所以整遍的时刻就是它那八笔
/// 读页共同的时刻，而它自己那八笔 store 从下一格起才算数。两侧要对齐的东西也因此更硬——
/// 【P78b】已在它自己那条 138 帧的骑行上证过"到达序列与域的弹遍序列是同一条"（笔数、先后、
/// `$7F`／行／列／八字节全同），可它的观察点不数页面改动，所以它说得出两侧是**同一批**，
/// 说不出这一遍落在**页面写流**的哪一格。本批补的正是那一格。
///
/// ★这条轴还是四条里唯一"同一帧内两遍互相踩"的：一台机器一帧里跑 slot 0 的擦与画、再跑
/// slot 1 的擦与画，slot 1 的擦读到的正是 slot 0 刚画完的那一页（【P157a】那句"`$69D6` 把
/// 一个记录的两遍都跑在同一帧里"）。⇒ 只要有任何一遍被记到了错误的格子上，第二遍的位置
/// 必然跟着错，这条证人不可能靠"整帧只比一次"糊过去。
///
/// 样本与★取样步长本身是一次发现：seed 0 那条 5,282 帧的命（【P154a】V4／【P164a】）上，
/// 前三条轴用的"每 250 帧追一帧"在这条轴上**只数到 0 笔到达**——seed 0 的首枚活炸弹记录到
/// f4,922 才出现（【P154a】），这条命的弹段只有最后 360 帧，1/250 的步长最多跨过它两次，
/// 而那两帧还能正好落在两次落弹之间。⇒ 本批改用 [`p169_ride_tracing_frames_from`]：
/// **f4,900 起每 10 帧追一帧**，得 39 帧／其中 **19 帧跑过弹遍**／**37 笔到达**（画遍 19／
/// 擦遍 18）／★**37 笔全部落在本帧最后一笔页面改动之前**／**18 帧**里同帧两笔到达被页画隔开。
/// 总体仍由 [`p169_probe_every_frame_sweep_of_one_life`] 打印（那条探针逐帧扫全命）。
///
/// ★两次变异自检（跑完即回滚，不入册）：取样 pc 换成画遍的返回地址 `$6A12` ⇒ 到达由 37 笔
/// 掉到 19 笔，防空转下限立刻红；板上位置 +1（＝"先把自己那八笔记完再记时刻"）⇒ f4,930 立刻
/// 报 `弹首异@0: 板上 11 / 域 10`。
#[test]
fn sampled_frames_place_their_bomb_arrivals_between_the_same_page_writes() {
    /// One frame in this many gets the unfused trace and the arrival timeline — inside the
    /// window below, which is where the drawer can be live at all.
    const TRACE_EVERY: u32 = 10;
    /// Where the sampling starts: 【P154a】 measured seed 0's **first live bomb record** on
    /// f4,922, so this opens just before it. Frames below this line are not traced and not
    /// counted — see [].
    const BOMB_WINDOW_START: u32 = 4_900;
    /// 【P154a】V4 / 【P164a】seed 0: the same life 【P169a】swept.
    const DEATH_FRAME: u32 = 5_282;
    /// Arrivals across the sampled frames. 【P173a】 measured **37** in 19 of the 39 traced
    /// frames. Pinned as a floor so a witness that stopped reaching the bomb segment at
    /// all — sampling moved, the fused layer stopped being defused, the ride changed shape
    /// — cannot pass on empty frames.
    const BOMB_ARRIVAL_FLOOR: usize = 30;
    /// Frames where **two or more** of that frame's arrivals are separated by page writes,
    /// i.e. the later one is placed against the earlier one's paint — the case this axis is
    /// the only one of the four that has. 【P173a】 measured 18 such frames of 19 that ran a
    /// pass at all (two live records give up to four arrivals in one frame).
    const BOMB_TWO_OR_MORE_FRAMES: usize = 10;
    let (death, verdicts) = p169_ride_tracing_frames_from(
        0,
        TRACE_EVERY,
        BOMB_WINDOW_START,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(death, DEATH_FRAME, "the bomb sweep must ride the same life");
    let arrivals: usize = verdicts.iter().map(|v| v.bomb_arrivals).sum();
    let inside: usize = verdicts.iter().map(|v| v.bombs_inside_the_writes()).sum();
    let frames_with_a_pass = verdicts.iter().filter(|v| v.bomb_arrivals > 0).count();
    let interleaved = verdicts
        .iter()
        .filter(|v| v.bombs_inside_the_writes() >= 2)
        .count();
    let armed: usize = verdicts.iter().map(|v| v.bomb_arrivals_armed).sum();
    println!(
        "弹位扫命：追踪 {} 帧｜其中 {} 帧跑过弹遍｜到达 {} 笔（画遍 {armed}／擦遍 {}）｜画中到达 {} 笔｜同帧两笔以上且都被页画夹着 {} 帧",
        verdicts.len(),
        frames_with_a_pass,
        arrivals,
        arrivals - armed,
        inside,
        interleaved
    );
    assert!(
        arrivals >= BOMB_ARRIVAL_FLOOR,
        "防空转下限：【P173a】在这批样本里数到 {BOMB_ARRIVAL_FLOOR} 笔到达，实得 {arrivals}"
    );
    assert!(
        interleaved >= BOMB_TWO_OR_MORE_FRAMES,
        "至少 {BOMB_TWO_OR_MORE_FRAMES} 帧里要有两笔到达被页面改动隔开，否则这条证人从没看过同帧两遍互相踩"
    );
    assert!(
        armed > 0 && armed < arrivals,
        "弹位这一列要两种遍都见过才算数：擦遍与画遍各位于一侧才比得出旗标，实得 {arrivals} 笔里          画遍 {armed} 笔"
    );
    assert_eq!(
        inside, arrivals,
        "这 {} 笔到达没有一笔落在本帧最后一笔页面改动之后——每遍到达之后紧跟着就是它自己那八笔          XOR（★例外只在某一整遍的掩码八个字节全为零、且本帧此后无人再写页时才会出现，那是探针要问的          问题，不是这条证人可以悄悄放过的）",
        arrivals
    );
    for verdict in &verdicts {
        assert_eq!(
            verdict.domain_bomb_overflow, 0,
            "frame {}: the domain's per-frame arrival window overflowed, so its stream is \
             truncated and the comparison below is partial",
            verdict.frame
        );
        assert_eq!(
            verdict.bomb_arrivals,
            verdict.domain_bomb_arrivals as usize,
            "frame {}: the board reached the merge body {} times, the domain issued {} \
             passes — 【P78b】's 1:1 sequence claim broken on this ride: {}",
            verdict.frame,
            verdict.bomb_arrivals,
            verdict.domain_bomb_arrivals,
            verdict.describe()
        );
        assert!(
            verdict.bombs_in_place(),
            "frame {}: a bomb pass arrived at a page the board had not painted that far yet, \
             or had painted further (or the two sides disagree on which pass it was): {}",
            verdict.frame,
            verdict.describe()
        );
    }
}

/// 【P169a】probe: the same sweep with **no** sampling — every frame of the life compared.
///
/// Cost is the point of the constant below, so it is printed rather than guessed at.
#[test]
#[ignore = "P169a probe: every frame of a whole life"]
fn p169_probe_every_frame_sweep_of_one_life() {
    let started = std::time::Instant::now();
    let (death, verdicts) =
        p169_ride_tracing_frames(0, 1, 20_000, p156_bombs_first_hand, p156_dense_trigger);
    let bad: Vec<&P169FrameVerdict> = verdicts.iter().filter(|v| !v.fully_ordered()).collect();
    let total: usize = verdicts.iter().map(|v| v.machine).sum();
    // 【P172a】the same sweep is the population this batch's thin CI sample is drawn
    // from: how many para readings the life really takes, and how many of them are in
    // place. The CI witness samples one frame in 250 and sees a handful.
    let para_reads: usize = verdicts.iter().map(|v| v.para_reads).sum();
    let para_in_place: usize = verdicts.iter().filter(|v| v.paras_in_place()).count();
    let para_frames = verdicts.iter().filter(|v| v.para_reads > 0).count();
    // 【P173a】the same for the bomb drawer's arrivals: how many merge passes the life
    // really runs, and how many frames place every one of them in the same spot.
    let bomb_arrivals: usize = verdicts.iter().map(|v| v.bomb_arrivals).sum();
    let bomb_in_place: usize = verdicts.iter().filter(|v| v.bombs_in_place()).count();
    let bomb_frames = verdicts.iter().filter(|v| v.bomb_arrivals > 0).count();
    let bomb_inside: usize = verdicts.iter().map(|v| v.bombs_inside_the_writes()).sum();
    let busiest = verdicts
        .iter()
        .max_by_key(|v| v.machine)
        .map_or_else(String::new, |v| v.describe());
    println!(
        "逐帧扫命：死亡帧 {death}｜追踪 {} 帧｜页面改动合计 {total} 笔｜非全序 {} 帧｜用时 {:.1} s",
        verdicts.len(),
        bad.len(),
        started.elapsed().as_secs_f64()
    );
    println!(
        "伞读总体：{para_frames} 帧画过伞兵｜读 {para_reads} 笔｜伞位同的帧 {para_in_place}/{}",
        verdicts.len()
    );
    println!(
        "弹位总体：{bomb_frames} 帧跑过弹遍｜到达 {bomb_arrivals} 笔｜画中到达 {bomb_inside} 笔｜弹位同的帧 {bomb_in_place}/{}",
        verdicts.len()
    );
    println!("最忙的一帧：{busiest}");
    for v in bad.iter().take(12) {
        println!("  不全序：{}", v.describe());
    }
}

/// 【P174a】**扬声器的一串响落在帧内哪一格，两侧同格**——把那条位置流从"读页的观察
/// 者"扩到**不写页面一个字节**的副作用上。
///
/// 前四条轴（【P170a】弹壳读、【P171a】破片闸、【P172a】伞兵读、【P173a】炸弹遍到达）
/// 观察的都是"页面读"。这条轴观察的是**发声**：全游戏只有两条指令碰 `$C030` —
/// `make_sounds` 里 `$6CBA` 步循环的 `$6CBE LDA $C030`（帧体走两遍：`$4138` 的 call A、
/// `do_updates` 里 `$4280` 的 call B），和 `$628A` 飞艇遍末尾的转子忙等 `$6360 BIT $C030`。
/// 它们一个页面字节都不写，所以"这一串响在第几格"完全由**帧里别人画到哪**决定 ⇒
/// 它是帧内顺序最干净的证人：域里把发声放错一段，位置立刻错，没有任何"两边都读同一页"
/// 的余地可藏。【P122a】已在它自己那条骑行上以**周期步长**认过这三条支（谁读的、几笔、
/// 11 周期 stride），但它的观察点不数页面改动，所以说不出"响在画的哪一段之间"。
///
/// 实测（seed 0 那条 5,282 帧的命／【P154a】V4／【P164a】，每 250 帧追一帧）：
/// 追踪 21 帧／**20 帧有声**／**51 串**／**695 笔** `$C030` 读／**11 帧三段齐全**
/// （call A＋转子＋call B 同帧）／**11 帧**同时有发声与活的破片闸调用，其中
/// **0 帧**有响落在首次闸调用之后（`$4138`/`$6360`/`$4280` 全在 `$52EE` 之前）。
///
/// ★**51 串里 42 串落在本帧最后一笔页面改动之前**——那一串响的位置由"帧里已经画了多少"
/// 决定，逐帧喂一次页面的模型对这部分**永远**答错。剩下 **9 串落在帧尾（位置＝本帧最后一格）
/// 是机器行为而不是模型缺陷**：那几帧在 `$4280` 之后不再画任何页面字节（弹壳已落、无破片、
/// `$4154` 的 gun timer 不触发 `redraw_gun`），所以"响在最后"两侧同格 ⇒ 域不把它记成差异，
/// 只记成同一个位置上的一笔。⇒ 本批把"画中有声"当**下限**证（42 那一半才是硬的那一半），
/// 把"每串同格"当**全量**证。域侧每帧恰到三笔到达（含门闸关着、一笔都不响的那几笔），
/// 与板上"只数到响的那些串"互补：`sound_strobes == domain_sound_strobes`
/// 就是"哑的那几笔两侧都哑"。
///
/// ★三次变异自检（跑完即回滚，不入册）：① 板上位置整体 +1（＝"先把本步算进格数再记
/// 时刻"）⇒ f250 立刻报 `声首异@0: 板上 1 / 域 0`；② 把 `$6360` 从采样 pc 里去掉
/// ⇒ 串数由 51 掉到 39，防空转下限立刻红；③ ★把**域的**转子到达改到 call B 之后再记
/// （＝把帧内一条支挪位，两侧仍各有三笔、总读数为同一数）⇒ f250 立刻红——这条最要紧，
/// 它说明这条轴真的在检"域把发声放在帧里哪一段"，而不是只在数总数。
#[test]
fn the_speaker_bursts_land_between_the_same_page_writes() {
    /// One frame in this many gets the unfused trace and the speaker timeline. Sound is
    /// not a rare segment the way 【P173a】's bombs were: 20 of the 21 frames this stride
    /// reaches carry a burst, so no window has to be aimed at it.
    const TRACE_EVERY: u32 = 250;
    /// 【P154a】V4 / 【P164a】seed 0: the same life 【P169a】swept.
    const DEATH_FRAME: u32 = 5_282;
    /// Bursts across the sampled frames — 【P174a】's measurement. Zero would mean the
    /// sampling had stopped reaching the sound segments at all.
    const BURST_FLOOR: usize = 51;
    /// `$C030` reads behind those bursts: nine per sounding `make_sounds` entry plus the
    /// rotor's `$23 - $6429`, which is what makes this axis a **count** and not a flag.
    const STROBE_FLOOR: usize = 695;
    /// Frames whose three legs all sounded — the sample has to contain at least one frame
    /// where call A, the rotor and call B are separated on this axis, or the ordering
    /// claim below would ride on a single burst.
    const THREE_LEGS_FRAME_FLOOR: usize = 11;
    /// ★Of the 51 bursts, how many 【P174a】 measured **inside** the frame's paint — placed
    /// before its frame's last page change. The other nine sit at the frame's last position
    /// because those frames store no page byte after `$4280` at all, which the domain
    /// reproduces as the same position rather than as a difference: this is a floor, and the
    /// whole claim is the per-frame position equality below.
    const STROBE_INSIDE_FLOOR: usize = 40;
    /// The frame body's three bursts, stamped every frame whether they sound or not.
    const DOMAIN_BURSTS_PER_FRAME: usize = 3;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    assert_eq!(
        death, DEATH_FRAME,
        "the speaker sweep must ride the same life"
    );
    let bursts: usize = verdicts.iter().map(|v| v.sound_runs).sum();
    let strobes: usize = verdicts.iter().map(|v| v.sound_strobes).sum();
    let frames_with_sound = verdicts.iter().filter(|v| v.sound_runs > 0).count();
    let three_legs = verdicts.iter().filter(|v| v.sound_runs == 3).count();
    let inside: usize = verdicts.iter().map(|v| v.sounds_inside_the_writes()).sum();
    let pairs: Vec<(u32, u32)> = verdicts.iter().filter_map(|v| v.sounds_gate_pair).collect();
    println!(
        "声位扫命：追踪 {} 帧｜其中 {frames_with_sound} 帧有声｜串 {bursts}｜读 {strobes}｜三段帧 {three_legs}｜画中有声 {inside}｜声与闸同帧 {} 对",
        verdicts.len(),
        pairs.len()
    );
    assert!(
        bursts >= BURST_FLOOR,
        "anti-vacuity floor: 【P174a】 counted {BURST_FLOOR} bursts in this sample, got {bursts}"
    );
    assert!(
        strobes >= STROBE_FLOOR,
        "anti-vacuity floor: 【P174a】 counted {STROBE_FLOOR} `$C030` reads behind them, got {strobes}"
    );
    assert!(
        three_legs >= THREE_LEGS_FRAME_FLOOR,
        "at least {THREE_LEGS_FRAME_FLOOR} sampled frames have to sound on all three legs, or \
         this witness never saw call A, the rotor and call B separated on one axis (got {three_legs})"
    );
    // ★The hard half: a burst placed **while the page is still being painted** is a fact a
    // once-per-frame feed cannot represent — the distinction 【P170a】 drew for the shell's
    // readings, now on a side effect that writes no byte of the page itself. The complement
    // is not a failure: a burst at the frame's last position is a frame that stores nothing
    // after `$4280`, and both sides print that same position.
    assert!(
        inside >= STROBE_INSIDE_FLOOR,
        "anti-vacuity floor: 【P174a】 measured 42 of 51 bursts placed inside the frame's \
         paint, got {inside} of {bursts} — a drop here means the sampling stopped reaching a \
         sounding segment that the page is still being painted around"
    );
    for verdict in &verdicts {
        assert_eq!(
            verdict.domain_sound_arrivals, DOMAIN_BURSTS_PER_FRAME,
            "frame {}: the domain's frame stamps three bursts (call A, the rotor delay, call \
             B) whether they sound or not; anything else means a call site stopped noting",
            verdict.frame
        );
        assert_eq!(
            verdict.domain_sound_overflow, 0,
            "frame {}: the per-frame burst window overflowed, so its stream is truncated and \
             the comparison below is partial",
            verdict.frame
        );
        assert!(
            verdict.sounds_in_place(),
            "frame {}: a burst was placed by a model that had painted a different amount of \
             page than the board had: {}",
            verdict.frame,
            verdict.describe()
        );
        // The cross-axis half: the speaker sits **above** the shrapnel scan in the frame,
        // so no burst of this frame may land after its first live gate call. Two different
        // observers, one axis, so this is an ordering claim neither stream makes alone.
        if let Some((sound, gate)) = verdict.sounds_gate_pair {
            assert!(
                sound <= gate,
                "frame {}: a speaker burst was placed at {sound}, past this frame's first live \
                 `$5460` gate call at {gate} — the board runs `$4138`/`$6360`/`$4280` before \
                 `$52EE`, so a model that puts the sound past the scan has moved a segment",
                verdict.frame
            );
        }
    }
    assert!(
        !pairs.is_empty(),
        "at least one sampled frame must carry both a burst and a live gate call, or the \
         ordering claim above never ran"
    );
}

/// 【P174a】probe: where in the frame does each speaker burst land, printed frame by frame.
///
/// A measurement pass, kept so the numbers behind 【P174a】's floors can be re-read without
/// re-deriving the sampling. It prints every traced frame's board runs and the domain's
/// three arrivals side by side.
#[test]
#[ignore = "P174a probe"]
fn p174_probe_speaker_positions_of_one_life() {
    /// One frame in this many gets the unfused trace.
    const TRACE_EVERY: u32 = 250;
    let (death, verdicts) = p169_ride_tracing_frames(
        0,
        TRACE_EVERY,
        20_000,
        p156_bombs_first_hand,
        p156_dense_trigger,
    );
    let bursts: usize = verdicts.iter().map(|v| v.sound_runs).sum();
    let strobes: usize = verdicts.iter().map(|v| v.sound_strobes).sum();
    let frames_with_sound = verdicts.iter().filter(|v| v.sound_runs > 0).count();
    println!(
        "声位探命：命长 {death}｜追踪 {} 帧｜其中 {frames_with_sound} 帧有声｜段 {bursts}｜读 {strobes}",
        verdicts.len()
    );
    for verdict in &verdicts {
        if verdict.sound_runs > 0 || verdict.domain_sound_arrivals > 0 {
            println!("  {}", verdict.describe());
        }
    }
    let three = verdicts.iter().filter(|v| v.sound_runs == 3).count();
    let pairs: Vec<(u32, u32)> = verdicts.iter().filter_map(|v| v.sounds_gate_pair).collect();
    let late_pairs = pairs.iter().filter(|(sound, gate)| sound > gate).count();
    println!(
        "三段帧 {three}｜声/闸同帧 {} 对｜声晚于闸 {late_pairs} 对｜域每帧到达 {:?}",
        pairs.len(),
        verdicts
            .iter()
            .map(|v| v.domain_sound_arrivals)
            .collect::<std::collections::BTreeSet<_>>()
    );
    let bad: Vec<&P169FrameVerdict> = verdicts
        .iter()
        .filter(|v| !v.sounds_in_place() || v.domain_sound_overflow > 0)
        .collect();
    println!("异位帧 {}", bad.len());
    for v in bad.iter().take(12) {
        println!("  声异位：{}", v.describe());
    }
}
