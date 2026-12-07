# Sabotage 例程目录（JS 复刻）

本文件由 `workshop/tools/gen_routine_doc.js` 从语义模式层注册表生成。
共 **50** 个命名例程 / 13 个域；地址为 6502 地址，
其中 **50** 个已用手写语义实现（`JS`），其余为 span 壳（`span`）。
区间为 `[entry, end)`。每个例程都以编译版逐帧差分为验收，20,000 帧 0 mismatch。

| 地址 | 结束 | 域 | 例程 | 实现 | 作用 |
|---|---|---|---|---|---|
| `$4000` | `$400E` | init | `cold_init` | JS | Clear score/high-score and fall into warm init (hand-written JS). |
| `$400E` | `$4044` | init | `warm_init` | JS | Update high score, clear text, delay and wait for start key (hand-written JS head; delay loop stays stubbed). |
| `$40B4` | `$40DD` | mainloop | `main_loop` | JS | Frame entry: difficulty/bomb delay dispatch into LateEntry (hand-written JS). |
| `$40DD` | `$4207` | mainloop | `late_entry` | JS | Per-frame game update, input, gun angle and explosion timer (hand-written JS). |
| `$4207` | `$4212` | input | `delay_41k` | JS | Busy-wait loop used by paddle/button timing (hand-written JS). |
| `$4212` | `$423F` | input | `read_paddle` | JS | Read selected paddle, normalize to gun angle 4..$34 (hand-written JS). |
| `$423F` | `$4261` | input | `check_button` | JS | Debounce fire button and call FireShell on a new press (hand-written JS). |
| `$427A` | `$42BB` | input | `do_updates` | JS | Per-frame update fan-out plus copy-protection hole check (hand-written JS). |
| `$42BC` | `$42D5` | init | `erase_and_start` | JS | Startup stub: clear $1D00-$1FFF, then jump to cold_init (hand-written JS). |
| `$441C` | `$454D` | para | `try_drop_para` | JS | Scan fliers/lanes and decide whether to spawn a paratrooper (hand-written JS). |
| `$454D` | `$4571` | para | `drop_para` | JS | Allocate a para slot at the chosen ground column (hand-written JS). |
| `$4624` | `$469D` | gun | `redraw_gun` | JS | XOR-erase old gun sprite and draw the new angle's sprite (hand-written JS). |
| `$4ABE` | `$4BC3` | para | `update_paras` | JS | Advance parachutes, handle landing/collateral, erase old sprites (hand-written JS). |
| `$4BC3` | `$4BCB` | para | `delay_168` | JS | Short busy-wait used around para drawing (hand-written JS). |
| `$4BCB` | `$4C32` | para | `draw_para_no_chute` | JS | Draw a falling paratrooper without a chute (hand-written JS). |
| `$4C32` | `$4CE6` | para | `draw_para_body` | JS | Draw chute/body and test the four body quadrants (hand-written JS). |
| `$4CE6` | `$4D36` | para | `check_fall_hit` | JS | Collision test for a falling para against the gun/ground (hand-written JS). |
| `$4D36` | `$4D4A` | para | `explode_para` | JS | Turn a hit para into shrapnel and score (hand-written JS). |
| `$510E` | `$526C` | shrapnel | `add_shrapnel` | JS | Allocate shrapnel fragments with velocity/color from a type. |
| `$52EE` | `$5420` | shrapnel | `update_shrapnel` | JS | Move/erase shrapnel, test ground and entity collisions. |
| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` | JS | XOR draw one shrapnel fragment and handle collision bits (hand-written JS). |
| `$5491` | `$5552` | shrapnel | `test_shrp_hit_para` | JS | Test shrapnel against parachute/body masks (hand-written JS). |
| `$5552` | `$5646` | shrapnel | `test_shrp_hit_flier` | JS | Test shrapnel against helicopter/bomber sprite masks (hand-written JS). |
| `$58F8` | `$5A6B` | sabotage | `check_sabotage` | JS | Detect breached ground and walk a saboteur toward the gun (hand-written JS). |
| `$5A6B` | `$5B26` | sabotage | `draw_walking_para` | JS | XOR draw the walking trooper animation frames (hand-written JS). |
| `$5BB8` | `$5BE0` | score | `increase_score` | JS | Add BCD score and redraw the scoreboard (hand-written JS). |
| `$5BE6` | `$5C12` | score | `reduce_score` | JS | Subtract BCD score, clamp at zero, redraw (hand-written JS). |
| `$5C12` | `$5C9D` | score | `do_draw_score` | JS | Convert score to four BCD digits and XOR glyphs into the HIRES scoreboard (hand-written JS). |
| `$5CEC` | `$5DE9` | init | `init_game` | JS | Clear entities, ground, playfield and draw the initial score (hand-written JS). |
| `$5DEA` | `$5E83` | shells | `fire_shell` | JS | Allocate a shell, set velocity from gun angle, draw muzzle (hand-written JS). |
| `$5EAC` | `$5FCF` | shells | `update_shells` | JS | Move shells, test para/bomb/flier collisions, erase old pixels (hand-written JS). |
| `$5FCF` | `$6018` | shells | `test_bomb_shot` | JS | Test shell against the two falling bombs (hand-written JS). |
| `$6018` | `$60AD` | shells | `test_para_shot` | JS | Test shell against para body masks and award score (hand-written JS). |
| `$619A` | `$6277` | flier | `try_create_flier` | JS | Spawn a helicopter/bomber in a free flier slot (hand-written JS). |
| `$628A` | `$6368` | flier | `update_fliers` | JS | Move fliers, update bomber counters, emit heli sound (hand-written JS). |
| `$6368` | `$6418` | flier | `erase_draw_flier` | JS | XOR-erase old flier bitmap and draw the new one (hand-written JS). |
| `$688A` | `$6923` | flier | `test_flier_shot` | JS | Test a shell against flier sprite masks (hand-written JS). |
| `$6928` | `$69D6` | bomb | `try_drop_bomb` | JS | Pick a bomber lane and drop a bomb if conditions allow (hand-written JS). |
| `$69D6` | `$6A87` | bomb | `update_bombs` | JS | Move bombs, erase old sprites, detect ground/gun impact (hand-written JS). |
| `$6A87` | `$6B1D` | bomb | `draw_bomb` | JS | XOR draw bomb bitmap and test shell collisions. |
| `$6B1D` | `$6B2F` | bomb | `bomb_shot_fx` | JS | Bomb destruction shrapnel, sound and score (hand-written JS). |
| `$6B2F` | `$6B49` | bomb | `add_bomb_shrapnel` | JS | Spawn bomb debris at the bomb position (hand-written JS). |
| `$6C06` | `$6C31` | sound | `explode_gun` | JS | Reset gun angle, erase base once, spawn explosion shrapnel (hand-written JS). |
| `$6C31` | `$6C5B` | sound | `draw_gun_base` | JS | XOR the static gun-base bitmap (hand-written JS). |
| `$6C5C` | `$6CD5` | sound | `make_sounds` | JS | Advance sound event and toggle speaker with per-event delay (hand-written JS). |
| `$6D8C` | `$7131` | text | `print_title` | JS | Clear the text page and print title, score, high score and instructions (hand-written JS). |
| `$7131` | `$7166` | text | `print_dec16` | JS | Print the 16-bit value in $7C/$7D as four decimal digits (hand-written JS). |
| `$7166` | `$718A` | text | `print_string` | JS | Print a high-bit-terminated string through OutputChar (hand-written JS). |
| `$718A` | `$719A` | text | `set_text_ptr` | JS | Load a text-page row pointer from text_line_addrs (hand-written JS). |
| `$719A` | `$71A3` | text | `output_char` | JS | Store one high-bit-set character and advance the column (hand-written JS). |

## 保留但运行期不执行的例程

| 地址 | 例程 | 说明 |
|---|---|---|
| `$4266` | `SelfDestruct` | 复制保护校验失败路径；复刻版不触发 |
| `$4270` | `SelfDestruct_Loop` | 自毁循环体 |
| `$42BC` | `EraseAndStart` | 启动桩：清 `$1D00-$1FFF` 后跳 `$4000`；数据层从其后开始 |

## 完整性闸门

`node workshop/tools/check_idiom_coverage.js` 扫描清单中的全部 JSR/JMP 目标，
断言每个可调用目标都落在上述命名例程的 span 内。当前 96 个目标全部覆盖。
