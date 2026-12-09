# Sabotage (Apple II, 1981) — 全量注释反汇编

本文件由 `workshop/tools/gen_disassembly.js` 从本项目自己的 ROM 镜像、
`translated/layout.json` 标签表和 `gen/sabotage.listing.json` 指令清单生成。
**注释为本项目自行整理，不复制任何第三方 listing 文本。**

## 覆盖范围

- 启动桩 `$1D00-$1FFF`：复制保护/重定位代码与数据。
- 游戏程序 `$4000-$73FF`：全部 13,312 字节，其中编译代码 6,796 字节 / 3,163 条指令。
- `$7303-$736A` 另有一段未被主程序引用的重复文本例程（55 条指令），为完整性一并反汇编。
- `$2000-$3FFF` 是 HIRES 页，运行时由游戏自行清零，不属程序镜像本身，故不列出。

## 记号

- `$XXXX` = 十六进制地址；`#$XX` = 立即数；`[addr]` = 内存内容。
- `A/X/Y` = 累加器/索引寄存器；`C/Z/N/V` = 进位/零/负/溢出标志。
- `←` 表示赋值；`→ label` 表示跳转/调用目标。
- 数据区以 `.byte` 列出，已知表/变量在行尾注释其用途。

## 例程索引

| 地址 | 结束 | 域 | 例程 | 实现 | 作用 |
|---|---|---|---|---|---|
| `$1D00` | `$1D03` | boot | `boot_start` | span | Boot stub entry: jump to the copy-protection / relocation code at $1D1F. |
| `$1D1F` | `$1DB5` | boot | `fill_holes` | span | Copy-protection hole filler: writes a checksum pattern, erases the stub, then relocates $2000-$5FFF to $4000-$7FFF. |
| `$4000` | `$400E` | init | `cold_init` | JS | Clear score/high-score and fall into warm init (hand-written JS). |
| `$400E` | `$4044` | init | `warm_init` | JS | Update high score, clear text, delay and wait for start key (hand-written JS head; delay loop stays stubbed). |
| `$4044` | `$40B4` | init | `warm_init_key_loop` | span | Warm-init key loop: wait for a key/steering input and update the title screen. |
| `$40B4` | `$40DD` | mainloop | `main_loop` | JS | Frame entry: difficulty/bomb delay dispatch into LateEntry (hand-written JS). |
| `$40DD` | `$4207` | mainloop | `late_entry` | JS | Per-frame game update, input, gun angle and explosion timer (hand-written JS). |
| `$4207` | `$4212` | input | `delay_41k` | JS | Busy-wait loop used by paddle/button timing (hand-written JS). |
| `$4212` | `$423F` | input | `read_paddle` | JS | Read selected paddle, normalize to gun angle 4..$34 (hand-written JS). |
| `$423F` | `$4261` | input | `check_button` | JS | Debounce fire button and call FireShell on a new press (hand-written JS). |
| `$4266` | `$427A` | protection | `self_destruct` | span | Copy-protection failure path: overwrite the program with $00 and loop. |
| `$427A` | `$42BB` | input | `do_updates` | JS | Per-frame update fan-out plus copy-protection hole check (hand-written JS). |
| `$42BC` | `$42D5` | init | `erase_and_start` | JS | Startup stub: clear $1D00-$1FFF, then jump to cold_init (hand-written JS). |
| `$42BC` | `$42D5` | boot | `erase_and_start` | span | Startup stub: clear $1D00-$1FFF, then jump to cold_init ($4000). |
| `$441C` | `$454D` | para | `try_drop_para` | JS | Scan fliers/lanes and decide whether to spawn a paratrooper (hand-written JS). |
| `$454D` | `$4571` | para | `drop_para` | JS | Allocate a para slot at the chosen ground column (hand-written JS). |
| `$4571` | `$45A0` | para | `drop_para_cont` | span | Drop-para tail: choose a free ground column, bump the ground height and initialise the para record. |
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
| `$7303` | `$736B` | text | `text_dup` | span | 未引用的重复文本例程副本（$7131-$71A2 的副本，主程序不调用）。 |

> `JS` = 已手写语义实现；`span` = 由编译指令流承载的语义壳。

## 反汇编清单

```asm
; ═══════════════════════════════════════════════════════════════════
; 启动桩与复制保护
; ═══════════════════════════════════════════════════════════════════


; ── $1D00  boot_start  [boot] ──
; Boot stub entry: jump to the copy-protection / relocation code at $1D1F.

boot_start:
$1D00  4C 1F 1D  JMP $1D1F        ; 跳转 fill_holes

copy_protect_data:
$1D03  7A 22 95 20 CA 10 F8 BA  .byte $7A,$22,$95,$20,$CA,$10,$F8,$BA ; 复制保护校验数据
$1D0B  CA CA CA CA 9A A0 00 B9  .byte $CA,$CA,$CA,$CA,$9A,$A0,$00,$B9 ; "JJJJ"
$1D13  4C 1D 9D 01 01 E8 C8 C0  .byte $4C,$1D,$9D,$01,$01,$E8,$C8,$C0
$1D1B  04 D0 F4 60              .byte $04,$D0,$F4,$60

; ── $1D1F  fill_holes  [boot] ──
; Copy-protection hole filler: writes a checksum pattern, erases the stub, then relocates $2000-$5FFF to $4000-$7FFF.

fill_holes:
$1D1F  A9 04     LDA #$04         ; A ← #$04
$1D21  85 01     STA $01          ; [$0001] ← A
$1D23  A9 78     LDA #$78         ; A ← #$78
$1D25  85 00     STA $00          ; [$0000] ← A
$1D27  A2 08     LDX #$08         ; X ← #$08
$1D29  A9 34     LDA #$34         ; A ← #$34
FillHoles_Loop1:
$1D2B  A0 07     LDY #$07         ; Y ← #$07
FillHoles_Loop2:
$1D2D  49 65     EOR #$65         ; A ← A ^ #$65
$1D2F  18        CLC              ; 清进位 C
$1D30  69 92     ADC #$92         ; A ← A + #$92 + C
$1D32  91 00     STA ($00),Y      ; [($00)+Y] ← A
$1D34  88        DEY              ; Y ← Y-1
$1D35  10 F6     BPL $1D2D        ; 若 N=0 则跳转 FillHoles_Loop2
$1D37  CA        DEX              ; X ← X-1
$1D38  F0 0F     BEQ $1D49        ; 若 Z=1 则跳转 FillHoles_FillDone
$1D3A  48        PHA              ; 压栈 A
$1D3B  A5 00     LDA $00          ; A ← [$0000]
$1D3D  18        CLC              ; 清进位 C
$1D3E  69 80     ADC #$80         ; A ← A + #$80 + C
$1D40  85 00     STA $00          ; [$0000] ← A
$1D42  68        PLA              ; 出栈 → A
$1D43  90 E6     BCC $1D2B        ; 若 C=0 则跳转 FillHoles_Loop1
$1D45  E6 01     INC $01          ; [$0001] ← [$0001]+1
$1D47  B0 E2     BCS $1D2B        ; 若 C=1 则跳转 FillHoles_Loop1
FillHoles_FillDone:
$1D49  18        CLC              ; 清进位 C
$1D4A  90 04     BCC $1D50        ; 若 C=0 则跳转 FillHoles_EraseStart

reloc_vector:
$1D4C  FF 1D 1E 1D              .byte $FF,$1D,$1E,$1D ; 重定位指针（$1D1E/$1D1F）
FillHoles_EraseStart:
$1D50  A9 EA     LDA #$EA         ; A ← #$EA
$1D52  A2 50     LDX #$50         ; X ← #$50
FillHoles_EraseLoop:
$1D54  9D 00 1D  STA $1D00,X      ; [boot_start $1D00+X] ← A
$1D57  CA        DEX              ; X ← X-1
$1D58  D0 FA     BNE $1D54        ; 若 Z=0 则跳转 FillHoles_EraseLoop
$1D5A  A9 5F     LDA #$5F         ; A ← #$5F
$1D5C  85 79     STA $79          ; [$0079] ← A
$1D5E  A9 7F     LDA #$7F         ; A ← #$7F
$1D60  85 7B     STA $7B          ; [$007B] ← A
$1D62  A0 00     LDY #$00         ; Y ← #$00
$1D64  84 78     STY $78          ; [$0078] ← Y
$1D66  84 7A     STY $7A          ; [$007A] ← Y
$1D68  A2 40     LDX #$40         ; X ← #$40
FillHoles_CopyLoop:
$1D6A  B1 78     LDA ($78),Y      ; A ← [($78)+Y]
$1D6C  91 7A     STA ($7A),Y      ; [($7A)+Y] ← A
$1D6E  C8        INY              ; Y ← Y+1
$1D6F  D0 F9     BNE $1D6A        ; 若 Z=0 则跳转 FillHoles_CopyLoop
$1D71  C6 79     DEC $79          ; [$0079] ← [$0079]-1
$1D73  C6 7B     DEC $7B          ; [$007B] ← [$007B]-1
$1D75  CA        DEX              ; X ← X-1
$1D76  D0 F2     BNE $1D6A        ; 若 Z=0 则跳转 FillHoles_CopyLoop
$1D78  EE 63 42  INC $4263        ; [set_to_one $4263] ← [set_to_one $4263]+1
$1D7B  A2 20     LDX #$20         ; X ← #$20
$1D7D  8E F0 42  STX $42F0        ; [set_to_20 $42F0] ← X
$1D80  AD 61 42  LDA $4261        ; A ← [stop_vector $4261]
$1D83  AE 62 42  LDX $4262        ; X ← [$4262]
$1D86  8D F0 03  STA $03F0        ; [$03F0] ← A
$1D89  8E F1 03  STX $03F1        ; [$03F1] ← X
$1D8C  8D F2 03  STA $03F2        ; [$03F2] ← A
$1D8F  8E F3 03  STX $03F3        ; [$03F3] ← X
$1D92  8D F6 03  STA $03F6        ; [$03F6] ← A
$1D95  8E F7 03  STX $03F7        ; [$03F7] ← X
$1D98  8D F9 03  STA $03F9        ; [$03F9] ← A
$1D9B  8E FA 03  STX $03FA        ; [$03FA] ← X
$1D9E  8D FC 03  STA $03FC        ; [$03FC] ← A
$1DA1  8E FD 03  STX $03FD        ; [$03FD] ← X
$1DA4  8D FE 03  STA $03FE        ; [$03FE] ← A
$1DA7  8E FF 03  STX $03FF        ; [$03FF] ← X
$1DAA  AD F3 03  LDA $03F3        ; A ← [$03F3]
$1DAD  49 A5     EOR #$A5         ; A ← A ^ #$A5
$1DAF  8D F4 03  STA $03F4        ; [$03F4] ← A
$1DB2  4C BC 42  JMP $42BC        ; 跳转 erase_and_start
$1DB5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DBD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DC5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DCD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DD5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DDD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DE5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DED  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DF5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1DFD  00 00 00 4C 05 1E 3C 1E  .byte $00,$00,$00,$4C,$05,$1E,$3C,$1E
$1E05  A0 00 A9 55 59 13 1E 99  .byte $A0,$00,$A9,$55,$59,$13,$1E,$99
$1E0D  13 1E 88 D0 F5 EA FC 54  .byte $13,$1E,$88,$D0,$F5,$EA,$FC,$54 ; "Puj|T"
$1E15  D8 40 4A FC 55 1D 7D FB  .byte $D8,$40,$4A,$FC,$55,$1D,$7D,$FB ; "X@J|U"
$1E1D  BC E2 F5 55 D9 BE E2 9D  .byte $BC,$E2,$F5,$55,$D9,$BE,$E2,$9D ; "<buUY>b"
$1E25  D9 A1 E2 FC 57 D8 B9 E2  .byte $D9,$A1,$E2,$FC,$57,$D8,$B9,$E2 ; "Y!b|WX9b"
$1E2D  FC 59 D8 B8 E2 FC 55 D8  .byte $FC,$59,$D8,$B8,$E2,$FC,$55,$D8 ; "|YX8b|UX"
$1E35  A5 E2 FC C3 D8 A4 E2 F5  .byte $A5,$E2,$FC,$C3,$D8,$A4,$E2,$F5 ; "%b|CX$bu"
$1E3D  BD FC E2 75 8C 56 FC 55  .byte $BD,$FC,$E2,$75,$8C,$56,$FC,$55 ; "=|bu"
$1E45  D8 51 C3 D8 50 C3 D8 53  .byte $D8,$51,$C3,$D8,$50,$C3,$D8,$53 ; "XQCXPCXS"
$1E4D  C3 FC 55 D8 A1 E2 FC 56  .byte $C3,$FC,$55,$D8,$A1,$E2,$FC,$56 ; "C|UX!b|V"
$1E55  D8 B9 E2 F5 BD FC E2 75  .byte $D8,$B9,$E2,$F5,$BD,$FC,$E2,$75 ; "X9bu=|bu"
$1E5D  8C 56 FB BC E2 E8 DC 95  .byte $8C,$56,$FB,$BC,$E2,$E8,$DC,$95 ; "V{<bh\"
$1E65  FC 75 F5 75 75 FD A9 DD  .byte $FC,$75,$F5,$75,$75,$FD,$A9,$DD ; "|uuuu})]"
$1E6D  85 AF E8 DB 95 E8 D9 95  .byte $85,$AF,$E8,$DB,$95,$E8,$D9,$95
$1E75  45 AE 9C 80 A5 5E DD 85  .byte $45,$AE,$9C,$80,$A5,$5E,$DD,$85
$1E7D  A1 9B 43 4A A5 65 19 27  .byte $A1,$9B,$43,$4A,$A5,$65,$19,$27 ; "CJ%e"
$1E85  4B 9B 40 4A 85 B2 FC 5F  .byte $4B,$9B,$40,$4A,$85,$B2,$FC,$5F
$1E8D  D8 43 4A 1D 3D 1D 3D 1D  .byte $D8,$43,$4A,$1D,$3D,$1D,$3D,$1D
$1E95  3D BF 9B 43 4A 85 A1 F5  .byte $3D,$BF,$9B,$43,$4A,$85,$A1,$F5
$1E9D  55 E8 DB 95 E8 D9 95 45  .byte $55,$E8,$DB,$95,$E8,$D9,$95,$45
$1EA5  AE 9C 80 A5 5C 9D 85 A1  .byte $AE,$9C,$80,$A5,$5C,$9D,$85,$A1
$1EAD  BB 53 C3 19 F4 4B D9 50  .byte $BB,$53,$C3,$19,$F4,$4B,$D9,$50 ; "tKYP"
$1EB5  C3 FC AE D8 51 C3 F5 57  .byte $C3,$FC,$AE,$D8,$51,$C3,$F5,$57 ; "C|.XQCuW"
$1EBD  EC 51 C3 8C 55 C3 85 5B  .byte $EC,$51,$C3,$8C,$55,$C3,$85,$5B
$1EC5  DD 45 A0 E8 DD 95 FC 35  .byte $DD,$45,$A0,$E8,$DD,$95,$FC,$35 ; "]E h]"
$1ECD  D8 47 4B 19 50 4B 95 54  .byte $D8,$47,$4B,$19,$50,$4B,$95,$54
$1ED5  85 43 4D F8 50 C3 3C 57  .byte $85,$43,$4D,$F8,$50,$C3,$3C,$57 ; "CMxPC<W"
$1EDD  98 54 C3 E5 B6 6D F8 50  .byte $98,$54,$C3,$E5,$B6,$6D,$F8,$50 ; "TCe6mxP"
$1EE5  C3 BC 57 98 54 C3 C5 8D  .byte $C3,$BC,$57,$98,$54,$C3,$C5,$8D
$1EED  F5 43 EC AA 4B CC 56 55  .byte $F5,$43,$EC,$AA,$4B,$CC,$56,$55 ; "uCl*KLVU"
$1EF5  CD 85 56 19 56 55 DD 19  .byte $CD,$85,$56,$19,$56,$55,$DD,$19
$1EFD  BA 4B F5 55 FC 05 D0 55  .byte $BA,$4B,$F5,$55,$FC,$05,$D0,$55 ; ":KuU|"
$1F05  FC 55 D0 54 C4 55 B3 55  .byte $FC,$55,$D0,$54,$C4,$55,$B3,$55 ; "|UPTDU3U"
$1F0D  85 AF B3 54 A5 A3 D0 F4  .byte $85,$AF,$B3,$54,$A5,$A3,$D0,$F4 ; "/3T%#Pt"
$1F15  00 00 B9 27 1F 99 03 00  .byte $00,$00,$B9,$27,$1F,$99,$03,$00
$1F1D  98 D0 03 4C 03 00 88 4C  .byte $98,$D0,$03,$4C,$03,$00,$88,$4C
$1F25  17 1F A0 00 A9 50 85 00  .byte $17,$1F,$A0,$00,$A9,$50,$85,$00
$1F2D  A9 00 85 01 91 00 E6 00  .byte $A9,$00,$85,$01,$91,$00,$E6,$00
$1F35  D0 FA E6 01 F0 F6 D0 F4  .byte $D0,$FA,$E6,$01,$F0,$F6,$D0,$F4 ; "pvPt"
$1F3D  00 00 D4 00 00 00 00 00  .byte $00,$00,$D4,$00,$00,$00,$00,$00
$1F45  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F4D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F55  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F5D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F65  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F6D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F75  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F7D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F85  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F8D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F95  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1F9D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FA5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FAD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FB5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FBD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FC5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FCD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FD5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FDD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FE5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FED  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FF5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$1FFD  00 00 00                 .byte $00,$00,$00

; ═══════════════════════════════════════════════════════════════════
; 游戏程序（$4000-$73FF）
; ═══════════════════════════════════════════════════════════════════


; ── $4000  cold_init  [init] ──
; Clear score/high-score and fall into warm init (hand-written JS).

cold_init:
$4000  A9 00     LDA #$00         ; A ← #$00
$4002  8D EB 42  STA $42EB        ; [cur_score $42EB] ← A
$4005  8D EC 42  STA $42EC        ; [$42EC] ← A
$4008  8D E6 42  STA $42E6        ; [high_score $42E6] ← A
$400B  8D E7 42  STA $42E7        ; [$42E7] ← A

; ── $400E  warm_init  [init] ──
; Update high score, clear text, delay and wait for start key (hand-written JS head; delay loop stays stubbed).

warm_init:
$400E  AD EC 42  LDA $42EC        ; A ← [$42EC]
$4011  CD E7 42  CMP $42E7        ; 比较 A 与 [$42E7]
$4014  90 16     BCC $402C        ; 若 C=0 则跳转 WarmInit_NotHigh
$4016  D0 08     BNE $4020        ; 若 Z=0 则跳转 WarmInit_NewHigh
$4018  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$401B  CD E6 42  CMP $42E6        ; 比较 A 与 [high_score $42E6]
$401E  90 0C     BCC $402C        ; 若 C=0 则跳转 WarmInit_NotHigh
WarmInit_NewHigh:
$4020  AD EC 42  LDA $42EC        ; A ← [$42EC]
$4023  8D E7 42  STA $42E7        ; [$42E7] ← A
$4026  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$4029  8D E6 42  STA $42E6        ; [high_score $42E6] ← A
WarmInit_NotHigh:
$402C  20 8C 6D  JSR $6D8C        ; 调用 print_title
$402F  AD 51 C0  LDA $C051        ; A ← [$C051]  [TXTSET 文本模式]
$4032  AD 54 C0  LDA $C054        ; A ← [$C054]  [TXTPAGE1 文本页 1]
$4035  A0 00     LDY #$00         ; Y ← #$00
$4037  A2 00     LDX #$00         ; X ← #$00
WarmInit_PauseLoop:
$4039  CA        DEX              ; X ← X-1
$403A  D0 FD     BNE $4039        ; 若 Z=0 则跳转 WarmInit_PauseLoop
$403C  88        DEY              ; Y ← Y-1
$403D  D0 FA     BNE $4039        ; 若 Z=0 则跳转 WarmInit_PauseLoop
$403F  A2 00     LDX #$00         ; X ← #$00
$4041  8E 10 C0  STX $C010        ; [$C010] ← X  [KBDSTRB 清键盘选通]

; ── $4044  warm_init_key_loop  [init] ──
; Warm-init key loop: wait for a key/steering input and update the title screen.

warm_init_key_loop:
$4044  AD 00 C0  LDA $C000        ; A ← [$C000]  [KBD 键盘数据]
$4047  10 FB     BPL $4044        ; 若 N=0 则跳转 warm_init_key_loop
$4049  A2 00     LDX #$00         ; X ← #$00
$404B  8E 10 C0  STX $C010        ; [$C010] ← X  [KBDSTRB 清键盘选通]
$404E  8E AD 60  STX $60AD        ; [is_steerable $60AD] ← X
$4051  C9 CE     CMP #$CE         ; 比较 A 与 #$CE
$4053  F0 07     BEQ $405C        ; 若 Z=1 则跳转 WarmInit_GotSteer
$4055  C9 D9     CMP #$D9         ; 比较 A 与 #$D9
$4057  D0 EB     BNE $4044        ; 若 Z=0 则跳转 warm_init_key_loop
$4059  EE AD 60  INC $60AD        ; [is_steerable $60AD] ← [is_steerable $60AD]+1
WarmInit_GotSteer:
$405C  20 EC 5C  JSR $5CEC        ; 调用 init_game
$405F  AD 50 C0  LDA $C050        ; A ← [$C050]  [TXTCLR 图形模式]
$4062  AD 52 C0  LDA $C052        ; A ← [$C052]  [MIXCLR 全图形]
$4065  AD 57 C0  LDA $C057        ; A ← [$C057]  [HIRES 高分图形]
$4068  AD 54 C0  LDA $C054        ; A ← [$C054]  [TXTPAGE1 文本页 1]
$406B  A9 1E     LDA #$1E         ; A ← #$1E
$406D  8D D7 42  STA $42D7        ; [$42D7] ← A
$4070  A9 1E     LDA #$1E         ; A ← #$1E
$4072  8D D6 42  STA $42D6        ; [drop_event_ctr $42D6] ← A
$4075  A9 04     LDA #$04         ; A ← #$04
$4077  8D EA 42  STA $42EA        ; [cur_gun_angle $42EA] ← A
$407A  8D E1 42  STA $42E1        ; [target_gun_angle $42E1] ← A
$407D  A9 00     LDA #$00         ; A ← #$00
$407F  8D D8 42  STA $42D8        ; [btn_fire_ctr $42D8] ← A
$4082  8D EF 42  STA $42EF        ; [wave_counter $42EF] ← A
$4085  8D D9 42  STA $42D9        ; [delay_ctr $42D9] ← A
$4088  8D DA 42  STA $42DA        ; [$42DA] ← A
$408B  8D E2 42  STA $42E2        ; [heli_mode_ctr $42E2] ← A
$408E  8D E3 42  STA $42E3        ; [$42E3] ← A
$4091  8D E0 42  STA $42E0        ; [difficulty $42E0] ← A
$4094  8D DE 42  STA $42DE        ; [paddle_num $42DE] ← A
$4097  8D DF 42  STA $42DF        ; [paddle_sel_flag $42DF] ← A
$409A  20 12 42  JSR $4212        ; 调用 read_paddle
$409D  9D DC 42  STA $42DC,X      ; [paddle0_prev $42DC+X] ← A
$40A0  EE DE 42  INC $42DE        ; [paddle_num $42DE] ← [paddle_num $42DE]+1
$40A3  20 07 42  JSR $4207        ; 调用 delay_41k
$40A6  20 12 42  JSR $4212        ; 调用 read_paddle
$40A9  9D DC 42  STA $42DC,X      ; [paddle0_prev $42DC+X] ← A
$40AC  20 07 42  JSR $4207        ; 调用 delay_41k
$40AF  A2 FF     LDX #$FF         ; X ← #$FF
$40B1  4C DD 40  JMP $40DD        ; 跳转 late_entry

; ── $40B4  main_loop  [mainloop] ──
; Frame entry: difficulty/bomb delay dispatch into LateEntry (hand-written JS).

main_loop:
$40B4  AD D9 42  LDA $42D9        ; A ← [delay_ctr $42D9]
$40B7  F0 06     BEQ $40BF        ; 若 Z=1 则跳转 MainLoop_NotDelay
$40B9  CE D9 42  DEC $42D9        ; [delay_ctr $42D9] ← [delay_ctr $42D9]-1
$40BC  4C 2A 41  JMP $412A        ; 跳转 LateEntry_UpdateGame
MainLoop_NotDelay:
$40BF  AD DA 42  LDA $42DA        ; A ← [$42DA]
$40C2  F0 2C     BEQ $40F0        ; 若 Z=1 则跳转 LateEntry_UpdModeCtr
$40C4  AD DB 42  LDA $42DB        ; A ← [bomb_drop_ctr $42DB]
$40C7  D0 61     BNE $412A        ; 若 Z=0 则跳转 LateEntry_UpdateGame
$40C9  A9 64     LDA #$64         ; A ← #$64
$40CB  8D D9 42  STA $42D9        ; [delay_ctr $42D9] ← A
$40CE  A9 00     LDA #$00         ; A ← #$00
$40D0  8D EF 42  STA $42EF        ; [wave_counter $42EF] ← A
$40D3  8D DA 42  STA $42DA        ; [$42DA] ← A
$40D6  AE E0 42  LDX $42E0        ; X ← [difficulty $42E0]
$40D9  E0 05     CPX #$05         ; 比较 X 与 #$05
$40DB  F0 4D     BEQ $412A        ; 若 Z=1 则跳转 LateEntry_UpdateGame

; ── $40DD  late_entry  [mainloop] ──
; Per-frame game update, input, gun angle and explosion timer (hand-written JS).

late_entry:
$40DD  E8        INX              ; X ← X+1
$40DE  8E E0 42  STX $42E0        ; [difficulty $42E0] ← X
$40E1  8D DB 42  STA $42DB        ; [bomb_drop_ctr $42DB] ← A
$40E4  BD 0D 44  LDA $440D,X      ; A ← [para_thresholds $440D+X]
$40E7  8D ED 42  STA $42ED        ; [para_drop_threshold $42ED] ← A
$40EA  BD 13 44  LDA $4413,X      ; A ← [$4413+X]
$40ED  8D EE 42  STA $42EE        ; [flier_create_threshold $42EE] ← A
LateEntry_UpdModeCtr:
$40F0  EE E2 42  INC $42E2        ; [heli_mode_ctr $42E2] ← [heli_mode_ctr $42E2]+1
$40F3  D0 35     BNE $412A        ; 若 Z=0 则跳转 LateEntry_UpdateGame
$40F5  EE E3 42  INC $42E3        ; [$42E3] ← [$42E3]+1
$40F8  AD E3 42  LDA $42E3        ; A ← [$42E3]
$40FB  C9 03     CMP #$03         ; 比较 A 与 #$03
$40FD  90 2B     BCC $412A        ; 若 C=0 则跳转 LateEntry_UpdateGame
$40FF  A9 00     LDA #$00         ; A ← #$00
$4101  8D E3 42  STA $42E3        ; [$42E3] ← A
$4104  A9 06     LDA #$06         ; A ← #$06
$4106  8D D9 42  STA $42D9        ; [delay_ctr $42D9] ← A
$4109  EE EF 42  INC $42EF        ; [wave_counter $42EF] ← [wave_counter $42EF]+1
$410C  AD EF 42  LDA $42EF        ; A ← [wave_counter $42EF]
$410F  C9 06     CMP #$06         ; 比较 A 与 #$06
$4111  90 17     BCC $412A        ; 若 C=0 则跳转 LateEntry_UpdateGame
$4113  A9 01     LDA #$01         ; A ← #$01
$4115  8D EF 42  STA $42EF        ; [wave_counter $42EF] ← A
$4118  A9 64     LDA #$64         ; A ← #$64
$411A  8D D9 42  STA $42D9        ; [delay_ctr $42D9] ← A
$411D  8D DA 42  STA $42DA        ; [$42DA] ← A
$4120  AE E0 42  LDX $42E0        ; X ← [difficulty $42E0]
$4123  E8        INX              ; X ← X+1
$4124  8A        TXA              ; A ← X
$4125  0A        ASL A            ; A ← 左移一位
$4126  0A        ASL A            ; A ← 左移一位
$4127  8D DB 42  STA $42DB        ; [bomb_drop_ctr $42DB] ← A
LateEntry_UpdateGame:
$412A  AD 63 42  LDA $4263        ; A ← [set_to_one $4263]
$412D  F0 22     BEQ $4151        ; 若 Z=1 则跳转 LateEntry_SkipMost
$412F  20 F8 58  JSR $58F8        ; 调用 check_sabotage
$4132  20 BE 4A  JSR $4ABE        ; 调用 update_paras
$4135  20 3F 42  JSR $423F        ; 调用 check_button
$4138  20 5C 6C  JSR $6C5C        ; 调用 make_sounds
$413B  20 AC 5E  JSR $5EAC        ; 调用 update_shells
$413E  20 D6 69  JSR $69D6        ; 调用 update_bombs
$4141  CE D6 42  DEC $42D6        ; [drop_event_ctr $42D6] ← [drop_event_ctr $42D6]-1
$4144  D0 0B     BNE $4151        ; 若 Z=0 则跳转 LateEntry_SkipMost
$4146  A9 15     LDA #$15         ; A ← #$15
$4148  8D D6 42  STA $42D6        ; [drop_event_ctr $42D6] ← A
$414B  20 1C 44  JSR $441C        ; 调用 try_drop_para
$414E  20 28 69  JSR $6928        ; 调用 try_drop_bomb
LateEntry_SkipMost:
$4151  20 7A 42  JSR $427A        ; 调用 do_updates
$4154  AD E8 42  LDA $42E8        ; A ← [gun_destroy_timer $42E8]
$4157  D0 03     BNE $415C        ; 若 Z=0 则跳转 LateEntry_SkipDraw
$4159  20 24 46  JSR $4624        ; 调用 redraw_gun
LateEntry_SkipDraw:
$415C  20 3F 42  JSR $423F        ; 调用 check_button
$415F  CE D7 42  DEC $42D7        ; [$42D7] ← [$42D7]-1
$4162  D0 08     BNE $416C        ; 若 Z=0 则跳转 LateEntry_ReadKeyboard
$4164  A9 0A     LDA #$0A         ; A ← #$0A
$4166  8D D7 42  STA $42D7        ; [$42D7] ← A
$4169  20 9A 61  JSR $619A        ; 调用 try_create_flier
LateEntry_ReadKeyboard:
$416C  AD 00 C0  LDA $C000        ; A ← [$C000]  [KBD 键盘数据]
$416F  10 30     BPL $41A1        ; 若 N=0 则跳转 LateEntry_NoKeyHit
$4171  A2 00     LDX #$00         ; X ← #$00
$4173  8E 10 C0  STX $C010        ; [$C010] ← X  [KBDSTRB 清键盘选通]
$4176  C9 C4     CMP #$C4         ; 比较 A 与 #$C4
$4178  D0 0D     BNE $4187        ; 若 Z=0 则跳转 LateEntry_NotLfKey
$417A  AD E1 42  LDA $42E1        ; A ← [target_gun_angle $42E1]
$417D  69 05     ADC #$05         ; A ← A + #$05 + C
$417F  C9 35     CMP #$35         ; 比较 A 与 #$35
$4181  90 15     BCC $4198        ; 若 C=0 则跳转 LateEntry_SetNewPosn
$4183  A9 34     LDA #$34         ; A ← #$34
$4185  B0 11     BCS $4198        ; 若 C=1 则跳转 LateEntry_SetNewPosn
LateEntry_NotLfKey:
$4187  C9 C6     CMP #$C6         ; 比较 A 与 #$C6
$4189  D0 13     BNE $419E        ; 若 Z=0 则跳转 LateEntry_NotRtKey
$418B  AD E1 42  LDA $42E1        ; A ← [target_gun_angle $42E1]
$418E  E9 06     SBC #$06         ; A ← A - #$06 - (1-C)
$4190  30 04     BMI $4196        ; 若 N=1 则跳转 LateEntry_IsNeg
$4192  C9 04     CMP #$04         ; 比较 A 与 #$04
$4194  B0 02     BCS $4198        ; 若 C=1 则跳转 LateEntry_SetNewPosn
LateEntry_IsNeg:
$4196  A9 04     LDA #$04         ; A ← #$04
LateEntry_SetNewPosn:
$4198  8D E1 42  STA $42E1        ; [target_gun_angle $42E1] ← A
$419B  4C A1 41  JMP $41A1        ; 跳转 LateEntry_NoKeyHit
LateEntry_NotRtKey:
$419E  20 EA 5D  JSR $5DEA        ; 调用 fire_shell
LateEntry_NoKeyHit:
$41A1  20 12 42  JSR $4212        ; 调用 read_paddle
$41A4  A8        TAY              ; Y ← A
$41A5  38        SEC              ; 置进位 C
$41A6  FD DC 42  SBC $42DC,X      ; A ← A - [paddle0_prev $42DC+X] - (1-C)
$41A9  C9 FF     CMP #$FF         ; 比较 A 与 #$FF
$41AB  B0 10     BCS $41BD        ; 若 C=1 则跳转 LateEntry_SmallMove
$41AD  C9 02     CMP #$02         ; 比较 A 与 #$02
$41AF  90 0C     BCC $41BD        ; 若 C=0 则跳转 LateEntry_SmallMove
$41B1  98        TYA              ; A ← Y
$41B2  9D DC 42  STA $42DC,X      ; [paddle0_prev $42DC+X] ← A
$41B5  8D E1 42  STA $42E1        ; [target_gun_angle $42E1] ← A
$41B8  A9 01     LDA #$01         ; A ← #$01
$41BA  8D DF 42  STA $42DF        ; [paddle_sel_flag $42DF] ← A
LateEntry_SmallMove:
$41BD  AD DF 42  LDA $42DF        ; A ← [paddle_sel_flag $42DF]
$41C0  D0 08     BNE $41CA        ; 若 Z=0 则跳转 LateEntry_NoFlip
$41C2  AD DE 42  LDA $42DE        ; A ← [paddle_num $42DE]
$41C5  49 01     EOR #$01         ; A ← A ^ #$01
$41C7  8D DE 42  STA $42DE        ; [paddle_num $42DE] ← A
LateEntry_NoFlip:
$41CA  AD E1 42  LDA $42E1        ; A ← [target_gun_angle $42E1]
$41CD  38        SEC              ; 置进位 C
$41CE  ED EA 42  SBC $42EA        ; A ← A - [cur_gun_angle $42EA] - (1-C)
$41D1  10 08     BPL $41DB        ; 若 N=0 则跳转 LateEntry_AnglePos
$41D3  C9 FC     CMP #$FC         ; 比较 A 与 #$FC
$41D5  B0 0A     BCS $41E1        ; 若 C=1 则跳转 LateEntry_DeltaOkay
$41D7  A9 FC     LDA #$FC         ; A ← #$FC
$41D9  30 06     BMI $41E1        ; 若 N=1 则跳转 LateEntry_DeltaOkay
LateEntry_AnglePos:
$41DB  C9 05     CMP #$05         ; 比较 A 与 #$05
$41DD  90 02     BCC $41E1        ; 若 C=0 则跳转 LateEntry_DeltaOkay
$41DF  A9 04     LDA #$04         ; A ← #$04
LateEntry_DeltaOkay:
$41E1  18        CLC              ; 清进位 C
$41E2  6D EA 42  ADC $42EA        ; A ← A + [cur_gun_angle $42EA] + C
$41E5  8D EA 42  STA $42EA        ; [cur_gun_angle $42EA] ← A
$41E8  AD E8 42  LDA $42E8        ; A ← [gun_destroy_timer $42E8]
$41EB  D0 03     BNE $41F0        ; 若 Z=0 则跳转 LateEntry_Explode
$41ED  4C B4 40  JMP $40B4        ; 跳转 main_loop
LateEntry_Explode:
$41F0  C9 FF     CMP #$FF         ; 比较 A 与 #$FF
$41F2  D0 08     BNE $41FC        ; 若 Z=0 则跳转 LateEntry_NotNew
$41F4  20 06 6C  JSR $6C06        ; 调用 explode_gun
$41F7  A9 64     LDA #$64         ; A ← #$64
$41F9  8D E8 42  STA $42E8        ; [gun_destroy_timer $42E8] ← A
LateEntry_NotNew:
$41FC  CE E8 42  DEC $42E8        ; [gun_destroy_timer $42E8] ← [gun_destroy_timer $42E8]-1
$41FF  F0 03     BEQ $4204        ; 若 Z=1 则跳转 LateEntry_JumpWarmInit
$4201  4C B4 40  JMP $40B4        ; 跳转 main_loop
LateEntry_JumpWarmInit:
$4204  4C 0E 40  JMP $400E        ; 跳转 warm_init

; ── $4207  delay_41k  [input] ──
; Busy-wait loop used by paddle/button timing (hand-written JS).

delay_41k:
$4207  A0 20     LDY #$20         ; Y ← #$20
$4209  A2 00     LDX #$00         ; X ← #$00
Delay41K_Loop:
$420B  CA        DEX              ; X ← X-1
$420C  D0 FD     BNE $420B        ; 若 Z=0 则跳转 Delay41K_Loop
$420E  88        DEY              ; Y ← Y-1
$420F  D0 FA     BNE $420B        ; 若 Z=0 则跳转 Delay41K_Loop
$4211  60        RTS              ; 返回

; ── $4212  read_paddle  [input] ──
; Read selected paddle, normalize to gun angle 4..$34 (hand-written JS).

read_paddle:
$4212  AE DE 42  LDX $42DE        ; X ← [paddle_num $42DE]
$4215  AD 70 C0  LDA $C070        ; A ← [$C070]  [PTRIG 触发桨]
$4218  A0 00     LDY #$00         ; Y ← #$00
$421A  EA        NOP              ; 空操作
$421B  EA        NOP              ; 空操作
ReadPaddle_PdlLoop:
$421C  BD 64 C0  LDA $C064,X      ; A ← [$C064+X]
$421F  10 04     BPL $4225        ; 若 N=0 则跳转 ReadPaddle_PdlDone
$4221  C8        INY              ; Y ← Y+1
$4222  D0 F8     BNE $421C        ; 若 Z=0 则跳转 ReadPaddle_PdlLoop
$4224  88        DEY              ; Y ← Y-1
ReadPaddle_PdlDone:
$4225  98        TYA              ; A ← Y
$4226  4A        LSR A            ; A ← 逻辑右移一位
$4227  4A        LSR A            ; A ← 逻辑右移一位
$4228  38        SEC              ; 置进位 C
$4229  E9 08     SBC #$08         ; A ← A - #$08 - (1-C)
$422B  10 02     BPL $422F        ; 若 N=0 则跳转 ReadPaddle_NonNeg
$422D  A9 00     LDA #$00         ; A ← #$00
ReadPaddle_NonNeg:
$422F  C9 31     CMP #$31         ; 比较 A 与 #$31
$4231  90 02     BCC $4235        ; 若 C=0 则跳转 ReadPaddle_NotBig
$4233  A9 30     LDA #$30         ; A ← #$30
ReadPaddle_NotBig:
$4235  85 74     STA $74          ; [$0074] ← A
$4237  A9 30     LDA #$30         ; A ← #$30
$4239  38        SEC              ; 置进位 C
$423A  E5 74     SBC $74          ; A ← A - [$0074] - (1-C)
$423C  69 03     ADC #$03         ; A ← A + #$03 + C
$423E  60        RTS              ; 返回

; ── $423F  check_button  [input] ──
; Debounce fire button and call FireShell on a new press (hand-written JS).

check_button:
$423F  AD DF 42  LDA $42DF        ; A ← [paddle_sel_flag $42DF]
$4242  F0 1C     BEQ $4260        ; 若 Z=1 则跳转 CheckButton_Return
$4244  AE D8 42  LDX $42D8        ; X ← [btn_fire_ctr $42D8]
$4247  F0 07     BEQ $4250        ; 若 Z=1 则跳转 CheckButton_CheckBtn
$4249  CA        DEX              ; X ← X-1
$424A  8E D8 42  STX $42D8        ; [btn_fire_ctr $42D8] ← X
$424D  4C 60 42  JMP $4260        ; 跳转 CheckButton_Return
CheckButton_CheckBtn:
$4250  AE DE 42  LDX $42DE        ; X ← [paddle_num $42DE]
$4253  BD 61 C0  LDA $C061,X      ; A ← [$C061+X]
$4256  10 08     BPL $4260        ; 若 N=0 则跳转 CheckButton_Return
$4258  20 EA 5D  JSR $5DEA        ; 调用 fire_shell
$425B  A9 0C     LDA #$0C         ; A ← #$0C
$425D  8D D8 42  STA $42D8        ; [btn_fire_ctr $42D8] ← A
CheckButton_Return:
$4260  60        RTS              ; 返回

stop_vector:
$4261  66 42                    .byte $66,$42 ; stop_vector

set_to_one:
$4263  00 BB 42                 .byte $00,$BB,$42 ; set_to_one

; ── $4266  self_destruct  [protection] ──
; Copy-protection failure path: overwrite the program with $00 and loop.

self_destruct:
$4266  A9 7F     LDA #$7F         ; A ← #$7F
$4268  85 75     STA $75          ; [$0075] ← A
$426A  A9 00     LDA #$00         ; A ← #$00
$426C  85 74     STA $74          ; [$0074] ← A
$426E  A0 00     LDY #$00         ; Y ← #$00
SelfDestruct_Loop:
$4270  91 74     STA ($74),Y      ; [($74)+Y] ← A
$4272  C8        INY              ; Y ← Y+1
$4273  D0 FB     BNE $4270        ; 若 Z=0 则跳转 SelfDestruct_Loop
$4275  C6 75     DEC $75          ; [$0075] ← [$0075]-1
$4277  4C 70 42  JMP $4270        ; 跳转 SelfDestruct_Loop

; ── $427A  do_updates  [input] ──
; Per-frame update fan-out plus copy-protection hole check (hand-written JS).

do_updates:
$427A  20 8A 62  JSR $628A        ; 调用 update_fliers
$427D  20 3F 42  JSR $423F        ; 调用 check_button
$4280  20 5C 6C  JSR $6C5C        ; 调用 make_sounds
$4283  20 EE 52  JSR $52EE        ; 调用 update_shrapnel
$4286  EE BB 42  INC $42BB        ; [cp_check_ctr $42BB] ← [cp_check_ctr $42BB]+1
$4289  D0 2F     BNE $42BA        ; 若 Z=0 则跳转 DoUpdates_Return
$428B  A9 04     LDA #$04         ; A ← #$04
$428D  85 01     STA $01          ; [$0001] ← A
$428F  A9 78     LDA #$78         ; A ← #$78
$4291  85 00     STA $00          ; [$0000] ← A
$4293  A2 08     LDX #$08         ; X ← #$08
$4295  A9 34     LDA #$34         ; A ← #$34
DoUpdates_HolesLoop:
$4297  A0 07     LDY #$07         ; Y ← #$07
DoUpdates_HoleLoop:
$4299  49 65     EOR #$65         ; A ← A ^ #$65
$429B  18        CLC              ; 清进位 C
$429C  69 92     ADC #$92         ; A ← A + #$92 + C
$429E  D1 00     CMP ($00),Y      ; 比较 A 与 [($00)+Y]
$42A0  F0 03     BEQ $42A5        ; 若 Z=1 则跳转 DoUpdates_Okay
$42A2  20 66 42  JSR $4266        ; 调用 self_destruct
DoUpdates_Okay:
$42A5  88        DEY              ; Y ← Y-1
$42A6  10 F1     BPL $4299        ; 若 N=0 则跳转 DoUpdates_HoleLoop
$42A8  CA        DEX              ; X ← X-1
$42A9  F0 0F     BEQ $42BA        ; 若 Z=1 则跳转 DoUpdates_Return
$42AB  48        PHA              ; 压栈 A
$42AC  A5 00     LDA $00          ; A ← [$0000]
$42AE  18        CLC              ; 清进位 C
$42AF  69 80     ADC #$80         ; A ← A + #$80 + C
$42B1  85 00     STA $00          ; [$0000] ← A
$42B3  68        PLA              ; 出栈 → A
$42B4  90 E1     BCC $4297        ; 若 C=0 则跳转 DoUpdates_HolesLoop
$42B6  E6 01     INC $01          ; [$0001] ← [$0001]+1
$42B8  B0 DD     BCS $4297        ; 若 C=1 则跳转 DoUpdates_HolesLoop
DoUpdates_Return:
$42BA  60        RTS              ; 返回

cp_check_ctr:
$42BB  00                       .byte $00 ; 复制保护校验计数器

; ── $42BC  erase_and_start  [boot] ──
; Startup stub: clear $1D00-$1FFF, then jump to cold_init ($4000).

erase_and_start:
$42BC  A2 03     LDX #$03         ; X ← #$03
$42BE  A9 1D     LDA #$1D         ; A ← #$1D
$42C0  85 75     STA $75          ; [$0075] ← A
$42C2  A9 00     LDA #$00         ; A ← #$00
$42C4  85 74     STA $74          ; [$0074] ← A
$42C6  A0 00     LDY #$00         ; Y ← #$00
EraseAndStart_Loop:
$42C8  91 74     STA ($74),Y      ; [($74)+Y] ← A
$42CA  C8        INY              ; Y ← Y+1
$42CB  D0 FB     BNE $42C8        ; 若 Z=0 则跳转 EraseAndStart_Loop
$42CD  E6 75     INC $75          ; [$0075] ← [$0075]+1
$42CF  CA        DEX              ; X ← X-1
$42D0  D0 F6     BNE $42C8        ; 若 Z=0 则跳转 EraseAndStart_Loop
$42D2  4C 00 40  JMP $4000        ; 跳转 cold_init
$42D5  00                       .byte $00

drop_event_ctr:
$42D6  00 00                    .byte $00,$00 ; 投放事件计数器

btn_fire_ctr:
$42D8  00                       .byte $00 ; 开火按钮去抖计数器

delay_ctr:
$42D9  00 00                    .byte $00,$00 ; 延迟计数器

bomb_drop_ctr:
$42DB  00                       .byte $00 ; 炸弹投放计数器

paddle0_prev:
$42DC  00                       .byte $00 ; 桨 0 上次值

paddle1_prev:
$42DD  00                       .byte $00 ; 桨 1 上次值

paddle_num:
$42DE  00                       .byte $00 ; 当前桨编号

paddle_sel_flag:
$42DF  00                       .byte $00 ; 桨选择标志

difficulty:
$42E0  00                       .byte $00 ; 难度

target_gun_angle:
$42E1  00                       .byte $00 ; 目标炮塔角度

heli_mode_ctr:
$42E2  00 00                    .byte $00,$00 ; 直升机模式计数器

rng_state:
$42E4  00 00                    .byte $00,$00 ; 随机数状态

high_score:
$42E6  00 00                    .byte $00,$00 ; 最高分（BCD，2 字节）

gun_destroy_timer:
$42E8  00                       .byte $00 ; 炮台被毁倒计时

old_gun_angle:
$42E9  00                       .byte $00 ; 旧炮塔角度

cur_gun_angle:
$42EA  00                       .byte $00 ; 当前炮塔角度

cur_score:
$42EB  00 00                    .byte $00,$00 ; 当前分数（BCD，2 字节）

para_drop_threshold:
$42ED  00                       .byte $00 ; 伞兵投放概率阈值

flier_create_threshold:
$42EE  00                       .byte $00 ; 飞机生成概率阈值

wave_counter:
$42EF  00                       .byte $00 ; 波次计数器（0-6）

set_to_20:
$42F0  00 00 00 00              .byte $00,$00,$00,$00 ; 常量 20

shell_base:
$42F4  01 00                    .byte $01,$00 ; 炮弹数组（8 槽，步长 9）

shell_x_hi:
$42F6  00                       .byte $00 ; shell_x_hi

shell_x_lo:
$42F7  00                       .byte $00 ; shell_x_lo

shell_y_hi:
$42F8  00                       .byte $00 ; shell_y_hi

shell_y_lo:
$42F9  00                       .byte $00 ; shell_y_lo

shell_dx_hi:
$42FA  00                       .byte $00 ; shell_dx_hi

shell_dx_lo:
$42FB  00                       .byte $00 ; shell_dx_lo

shell_dy_hi:
$42FC  00                       .byte $00 ; shell_dy_hi

shell_dy_lo:
$42FD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; shell_dy_lo
$4305  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$430D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4315  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$431D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4325  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$432D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4335  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$433D  00 00 00 00 00 00 00     .byte $00,$00,$00,$00,$00,$00,$00

flier_base:
$4344  00 00                    .byte $00,$00 ; 飞机数组（4 槽，步长 10）

flier_old_y:
$4346  00                       .byte $00 ; 飞机旧 Y 数组

flier_old_x_hi:
$4347  00                       .byte $00 ; 飞机旧 X 高字节数组

flier_old_x_lo:
$4348  00                       .byte $00 ; 飞机旧 X 低字节数组

flier_status:
$4349  00                       .byte $00 ; 飞机状态数组

flier_y:
$434A  00                       .byte $00 ; 飞机 Y 数组

flier_x_hi:
$434B  00                       .byte $00 ; 飞机 X 高字节数组

flier_x_lo:
$434C  00                       .byte $00 ; 飞机 X 低字节数组

flier_x_vel:
$434D  00                       .byte $00 ; 飞机 X 速度数组

flier_y_vel:
$434E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 飞机 Y 速度数组
$4356  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$435E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4366  00 00 00 00 00 00 00     .byte $00,$00,$00,$00,$00,$00,$00

para_status:
$436D  00                       .byte $00 ; 伞兵状态数组（8 槽，步长 5）

para_old_status:
$436E  00                       .byte $00 ; 伞兵旧状态数组

para_xpos:
$436F  00                       .byte $00 ; 伞兵 X 坐标数组

para_ypos:
$4370  00                       .byte $00 ; 伞兵 Y 数组

para_old_ypos:
$4371  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 伞兵旧 Y 数组
$4379  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4381  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4389  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4391  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4399  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43A1  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43A9  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43B1  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43B9  00 00 00 00              .byte $00,$00,$00,$00

unused_43bd?:
$43BD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; unused_43bd?
$43C5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43CD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43D5  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43DD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00

ground_height_0:
$43E5  00                       .byte $00 ; 地面高度数组（40 列）

ground_height_1:
$43E6  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; ground_height_1
$43EE  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43F6  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$43FE  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4406  00 00 00 00 00 00 00     .byte $00,$00,$00,$00,$00,$00,$00

para_thresholds:
$440D  50 78 A0 C8 E6 FE 40 64  .byte $50,$78,$A0,$C8,$E6,$FE,$40,$64 ; 伞兵生成阈值  "Px Hf~@d"
$4415  90 AE D6 FE 6C F2 42     .byte $90,$AE,$D6,$FE,$6C,$F2,$42 ; ".V~lrB"

; ── $441C  try_drop_para  [para] ──
; Scan fliers/lanes and decide whether to spawn a paratrooper (hand-written JS).

try_drop_para:
$441C  AD 28 5B  LDA $5B28        ; A ← [sabotage_side $5B28]
$441F  0D D9 42  ORA $42D9        ; A ← A | [delay_ctr $42D9]
$4422  0D DA 42  ORA $42DA        ; A ← A | [$42DA]
$4425  F0 01     BEQ $4428        ; 若 Z=1 则跳转 TryDropPara_DoTry
$4427  60        RTS              ; 返回
TryDropPara_DoTry:
$4428  A2 27     LDX #$27         ; X ← #$27
$442A  A9 00     LDA #$00         ; A ← #$00
TryDropPara_Loop_442C:
$442C  9D A1 45  STA $45A1,X      ; [$45A1+X] ← A
$442F  CA        DEX              ; X ← X-1
$4430  10 FA     BPL $442C        ; 若 N=0 则跳转 TryDropPara_Loop_442C
$4432  A0 00     LDY #$00         ; Y ← #$00
TryDropPara_Loop_4434:
$4434  B9 6D 43  LDA $436D,Y      ; A ← [para_status $436D+Y]
$4437  19 6E 43  ORA $436E,Y      ; A ← A | [para_old_status $436E+Y]
$443A  F0 06     BEQ $4442        ; 若 Z=1 则跳转 TryDropPara_NotAlive
$443C  BE 6F 43  LDX $436F,Y      ; X ← [para_xpos $436F+Y]
$443F  FE A1 45  INC $45A1,X      ; [$45A1+X] ← [$45A1+X]+1
TryDropPara_NotAlive:
$4442  98        TYA              ; A ← Y
$4443  18        CLC              ; 清进位 C
$4444  69 05     ADC #$05         ; A ← A + #$05 + C
$4446  A8        TAY              ; Y ← A
$4447  C0 28     CPY #$28         ; 比较 Y 与 #$28
$4449  90 E9     BCC $4434        ; 若 C=0 则跳转 TryDropPara_Loop_4434
$444B  A2 04     LDX #$04         ; X ← #$04
$444D  A9 FF     LDA #$FF         ; A ← #$FF
TryDropPara_Loop_444F:
$444F  9D D4 45  STA $45D4,X      ; [$45D4+X] ← A
$4452  CA        DEX              ; X ← X-1
$4453  D0 FA     BNE $444F        ; 若 Z=0 则跳转 TryDropPara_Loop_444F
$4455  A2 00     LDX #$00         ; X ← #$00
$4457  86 7A     STX $7A          ; [$007A] ← X
TryDropPara_FlierLoop:
$4459  86 78     STX $78          ; [$0078] ← X
$445B  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$445E  F0 56     BEQ $44B6        ; 若 Z=1 则跳转 TryDropPara_Next_44B6
$4460  BC 47 43  LDY $4347,X      ; Y ← [flier_old_x_hi $4347+X]
$4463  84 7B     STY $7B          ; [$007B] ← Y
$4465  4A        LSR A            ; A ← 逻辑右移一位
$4466  29 01     AND #$01         ; A ← A & #$01
$4468  85 79     STA $79          ; [$0079] ← A
$446A  F0 02     BEQ $446E        ; 若 Z=1 则跳转 TryDropPara_Leftward
$446C  88        DEY              ; Y ← Y-1
$446D  88        DEY              ; Y ← Y-1
TryDropPara_Leftward:
$446E  C0 00     CPY #$00         ; 比较 Y 与 #$00
$4470  10 02     BPL $4474        ; 若 N=0 则跳转 TryDropPara_OnLeft
$4472  A0 00     LDY #$00         ; Y ← #$00
TryDropPara_OnLeft:
$4474  84 76     STY $76          ; [$0076] ← Y
$4476  98        TYA              ; A ← Y
$4477  18        CLC              ; 清进位 C
$4478  69 05     ADC #$05         ; A ← A + #$05 + C
$447A  C9 28     CMP #$28         ; 比较 A 与 #$28
$447C  90 02     BCC $4480        ; 若 C=0 则跳转 TryDropPara_OnRight
$447E  A9 27     LDA #$27         ; A ← #$27
TryDropPara_OnRight:
$4480  85 77     STA $77          ; [$0077] ← A
$4482  AC EF 42  LDY $42EF        ; Y ← [wave_counter $42EF]
$4485  B9 77 62  LDA $6277,Y      ; A ← [flier_rows $6277+Y]
$4488  A0 00     LDY #$00         ; Y ← #$00
$448A  38        SEC              ; 置进位 C
$448B  FD 46 43  SBC $4346,X      ; A ← A - [flier_old_y $4346+X] - (1-C)
$448E  4C 95 44  JMP $4495        ; 跳转 TryDropPara_DidSub
TryDropPara_Iter:
$4491  C8        INY              ; Y ← Y+1
$4492  38        SEC              ; 置进位 C
$4493  E9 0E     SBC #$0E         ; A ← A - #$0E - (1-C)
TryDropPara_DidSub:
$4495  D0 FA     BNE $4491        ; 若 Z=0 则跳转 TryDropPara_Iter
$4497  A6 7A     LDX $7A          ; X ← [$007A]
$4499  98        TYA              ; A ← Y
$449A  9D D5 45  STA $45D5,X      ; [$45D5+X] ← A
$449D  A5 76     LDA $76          ; A ← [$0076]
$449F  9D CD 45  STA $45CD,X      ; [flier_drop_left $45CD+X] ← A
$44A2  A5 77     LDA $77          ; A ← [$0077]
$44A4  9D D1 45  STA $45D1,X      ; [$45D1+X] ← A
$44A7  A5 79     LDA $79          ; A ← [$0079]
$44A9  9D C9 45  STA $45C9,X      ; [flier_drop_dir $45C9+X] ← A
$44AC  D0 02     BNE $44B0        ; 若 Z=0 则跳转 TryDropPara_Rightward
$44AE  A9 02     LDA #$02         ; A ← #$02
TryDropPara_Rightward:
$44B0  18        CLC              ; 清进位 C
$44B1  65 7B     ADC $7B          ; A ← A + [$007B] + C
$44B3  9D D9 45  STA $45D9,X      ; [flier_drop_col $45D9+X] ← A
TryDropPara_Next_44B6:
$44B6  E6 7A     INC $7A          ; [$007A] ← [$007A]+1
$44B8  A5 78     LDA $78          ; A ← [$0078]
$44BA  18        CLC              ; 清进位 C
$44BB  69 0A     ADC #$0A         ; A ← A + #$0A + C
$44BD  AA        TAX              ; X ← A
$44BE  E0 28     CPX #$28         ; 比较 X 与 #$28
$44C0  90 97     BCC $4459        ; 若 C=0 则跳转 TryDropPara_FlierLoop
$44C2  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$44C5  29 1F     AND #$1F         ; A ← A & #$1F
$44C7  38        SEC              ; 置进位 C
TryDropPara_RngLoop:
$44C8  E9 04     SBC #$04         ; A ← A - #$04 - (1-C)
$44CA  B0 FC     BCS $44C8        ; 若 C=1 则跳转 TryDropPara_RngLoop
$44CC  69 04     ADC #$04         ; A ← A + #$04 + C
$44CE  AA        TAX              ; X ← A
TryDropPara_Loop_44CF:
$44CF  86 78     STX $78          ; [$0078] ← X
$44D1  AD E5 42  LDA $42E5        ; A ← [$42E5]
$44D4  48        PHA              ; 压栈 A
$44D5  2A        ROL A            ; A ← 循环左移一位
$44D6  68        PLA              ; 出栈 → A
$44D7  2A        ROL A            ; A ← 循环左移一位
$44D8  8D E5 42  STA $42E5        ; [$42E5] ← A
$44DB  BD D9 45  LDA $45D9,X      ; A ← [flier_drop_col $45D9+X]
$44DE  85 7B     STA $7B          ; [$007B] ← A
$44E0  BC D5 45  LDY $45D5,X      ; Y ← [$45D5+X]
$44E3  84 7D     STY $7D          ; [$007D] ← Y
$44E5  C0 08     CPY #$08         ; 比较 Y 与 #$08
$44E7  B0 56     BCS $453F        ; 若 C=1 则跳转 TryDropPara_Next_453F
$44E9  D9 14 46  CMP $4614,Y      ; 比较 A 与 [$4614+Y]
$44EC  90 51     BCC $453F        ; 若 C=0 则跳转 TryDropPara_Next_453F
$44EE  D9 1C 46  CMP $461C,Y      ; 比较 A 与 [$461C+Y]
$44F1  F0 02     BEQ $44F5        ; 若 Z=1 则跳转 TryDropPara_LROkay
$44F3  B0 4A     BCS $453F        ; 若 C=1 则跳转 TryDropPara_Next_453F
TryDropPara_LROkay:
$44F5  A2 03     LDX #$03         ; X ← #$03
TryDropPara_Loop1:
$44F7  A5 7D     LDA $7D          ; A ← [$007D]
$44F9  38        SEC              ; 置进位 C
$44FA  FD D5 45  SBC $45D5,X      ; A ← A - [$45D5+X] - (1-C)
$44FD  F0 3A     BEQ $4539        ; 若 Z=1 则跳转 TryDropPara_Next1
$44FF  90 38     BCC $4539        ; 若 C=0 则跳转 TryDropPara_Next1
$4501  0A        ASL A            ; A ← 左移一位
$4502  85 7E     STA $7E          ; [$007E] ← A
$4504  BC C9 45  LDY $45C9,X      ; Y ← [flier_drop_dir $45C9+X]
$4507  F0 16     BEQ $451F        ; 若 Z=1 则跳转 TryDropPara_Left1
$4509  18        CLC              ; 清进位 C
$450A  7D D1 45  ADC $45D1,X      ; A ← A + [$45D1+X] + C
$450D  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$450F  90 28     BCC $4539        ; 若 C=0 则跳转 TryDropPara_Next1
$4511  A5 7E     LDA $7E          ; A ← [$007E]
$4513  18        CLC              ; 清进位 C
$4514  7D CD 45  ADC $45CD,X      ; A ← A + [flier_drop_left $45CD+X] + C
$4517  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$4519  F0 24     BEQ $453F        ; 若 Z=1 则跳转 TryDropPara_Next_453F
$451B  90 22     BCC $453F        ; 若 C=0 则跳转 TryDropPara_Next_453F
$451D  B0 1A     BCS $4539        ; 若 C=1 则跳转 TryDropPara_Next1
TryDropPara_Left1:
$451F  BD D1 45  LDA $45D1,X      ; A ← [$45D1+X]
$4522  38        SEC              ; 置进位 C
$4523  E5 7E     SBC $7E          ; A ← A - [$007E] - (1-C)
$4525  30 12     BMI $4539        ; 若 N=1 则跳转 TryDropPara_Next1
$4527  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$4529  90 0E     BCC $4539        ; 若 C=0 则跳转 TryDropPara_Next1
$452B  BD CD 45  LDA $45CD,X      ; A ← [flier_drop_left $45CD+X]
$452E  38        SEC              ; 置进位 C
$452F  E5 7E     SBC $7E          ; A ← A - [$007E] - (1-C)
$4531  30 06     BMI $4539        ; 若 N=1 则跳转 TryDropPara_Next1
$4533  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$4535  F0 08     BEQ $453F        ; 若 Z=1 则跳转 TryDropPara_Next_453F
$4537  90 06     BCC $453F        ; 若 C=0 则跳转 TryDropPara_Next_453F
TryDropPara_Next1:
$4539  CA        DEX              ; X ← X-1
$453A  10 BB     BPL $44F7        ; 若 N=0 则跳转 TryDropPara_Loop1
$453C  20 4D 45  JSR $454D        ; 调用 drop_para
TryDropPara_Next_453F:
$453F  A6 78     LDX $78          ; X ← [$0078]
$4541  E8        INX              ; X ← X+1
$4542  E0 04     CPX #$04         ; 比较 X 与 #$04
$4544  90 02     BCC $4548        ; 若 C=0 则跳转 TryDropPara_Lt4
$4546  A2 00     LDX #$00         ; X ← #$00
TryDropPara_Lt4:
$4548  C6 7A     DEC $7A          ; [$007A] ← [$007A]-1
$454A  D0 83     BNE $44CF        ; 若 Z=0 则跳转 TryDropPara_Loop_44CF
$454C  60        RTS              ; 返回

; ── $454D  drop_para  [para] ──
; Allocate a para slot at the chosen ground column (hand-written JS).

drop_para:
$454D  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$4550  69 57     ADC #$57         ; A ← A + #$57 + C
$4552  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$4555  4D E5 42  EOR $42E5        ; A ← A ^ [$42E5]
$4558  CD ED 42  CMP $42ED        ; 比较 A 与 [para_drop_threshold $42ED]
$455B  B0 13     BCS $4570        ; 若 C=1 则跳转 DropPara_Return
$455D  A0 00     LDY #$00         ; Y ← #$00
DropPara_Loop:
$455F  B9 6D 43  LDA $436D,Y      ; A ← [para_status $436D+Y]
$4562  19 6E 43  ORA $436E,Y      ; A ← A | [para_old_status $436E+Y]
$4565  F0 0A     BEQ $4571        ; 若 Z=1 则跳转 drop_para_cont
$4567  98        TYA              ; A ← Y
$4568  18        CLC              ; 清进位 C
$4569  69 05     ADC #$05         ; A ← A + #$05 + C
$456B  A8        TAY              ; Y ← A
$456C  C0 28     CPY #$28         ; 比较 Y 与 #$28
$456E  90 EF     BCC $455F        ; 若 C=0 则跳转 DropPara_Loop
DropPara_Return:
$4570  60        RTS              ; 返回

; ── $4571  drop_para_cont  [para] ──
; Drop-para tail: choose a free ground column, bump the ground height and initialise the para record.

drop_para_cont:
$4571  A6 7B     LDX $7B          ; X ← [$007B]
$4573  18        CLC              ; 清进位 C
$4574  BD E5 43  LDA $43E5,X      ; A ← [ground_height_0 $43E5+X]
$4577  7D A1 45  ADC $45A1,X      ; A ← A + [$45A1+X] + C
$457A  C9 04     CMP #$04         ; 比较 A 与 #$04
$457C  B0 F2     BCS $4570        ; 若 C=1 则跳转 DropPara_Return
$457E  8A        TXA              ; A ← X
$457F  99 6F 43  STA $436F,Y      ; [para_xpos $436F+Y] ← A
$4582  FE A1 45  INC $45A1,X      ; [$45A1+X] ← [$45A1+X]+1
$4585  A6 7D     LDX $7D          ; X ← [$007D]
$4587  BD 0C 46  LDA $460C,X      ; A ← [para_fall_dist $460C+X]
$458A  99 6D 43  STA $436D,Y      ; [para_status $436D+Y] ← A
$458D  A5 78     LDA $78          ; A ← [$0078]
$458F  0A        ASL A            ; A ← 左移一位
$4590  85 74     STA $74          ; [$0074] ← A
$4592  0A        ASL A            ; A ← 左移一位
$4593  0A        ASL A            ; A ← 左移一位
$4594  65 74     ADC $74          ; A ← A + [$0074] + C
$4596  AA        TAX              ; X ← A
$4597  BD 46 43  LDA $4346,X      ; A ← [flier_old_y $4346+X]
$459A  69 0A     ADC #$0A         ; A ← A + #$0A + C
$459C  99 70 43  STA $4370,Y      ; [para_ypos $4370+Y] ← A
$459F  60        RTS              ; 返回
$45A0  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$45A8  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$45B0  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$45B8  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$45C0  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$45C8  00                       .byte $00

flier_drop_dir:
$45C9  00 00 00 00              .byte $00,$00,$00,$00 ; 飞机投放方向

flier_drop_left:
$45CD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 飞机左侧投放点
$45D5  00 00 00 00              .byte $00,$00,$00,$00

flier_drop_col:
$45D9  00 00 00 00 43 4F 50 59  .byte $00,$00,$00,$00,$43,$4F,$50,$59 ; 飞机投放列  "COPY"
$45E1  52 49 47 48 54 20 28 43  .byte $52,$49,$47,$48,$54,$20,$28,$43 ; "RIGHT (C"
$45E9  29 20 31 39 38 31 20 20  .byte $29,$20,$31,$39,$38,$31,$20,$20 ; ") 1981"
$45F1  4D 41 52 4B 20 41 4C 4C  .byte $4D,$41,$52,$4B,$20,$41,$4C,$4C ; "MARK ALL"
$45F9  45 4E 2C 20 4F 4E 20 4C  .byte $45,$4E,$2C,$20,$4F,$4E,$20,$4C ; "EN, ON L"
$4601  49 4E 45 20 53 59 53 54  .byte $49,$4E,$45,$20,$53,$59,$53,$54 ; "INE SYST"
$4609  45 4D 53                 .byte $45,$4D,$53

para_fall_dist:
$460C  85 89 8E 93 97 9C A1 A5  .byte $85,$89,$8E,$93,$97,$9C,$A1,$A5 ; 伞兵下落距离
$4614  05 05 07 09 0B 0D 0F 11  .byte $05,$05,$07,$09,$0B,$0D,$0F,$11
$461C  22 22 20 1E 1C 1A 18 16  .byte $22,$22,$20,$1E,$1C,$1A,$18,$16

; ── $4624  redraw_gun  [gun] ──
; XOR-erase old gun sprite and draw the new angle's sprite (hand-written JS).

redraw_gun:
$4624  AE E9 42  LDX $42E9        ; X ← [old_gun_angle $42E9]
$4627  EC EA 42  CPX $42EA        ; 比较 X 与 [cur_gun_angle $42EA]
$462A  F0 70     BEQ $469C        ; 若 Z=1 则跳转 RedrawGun_Return
$462C  BC 9D 46  LDY $469D,X      ; Y ← [$469D+X]
$462F  B9 D5 46  LDA $46D5,Y      ; A ← [gun_addrs $46D5+Y]
$4632  85 78     STA $78          ; [$0078] ← A
$4634  B9 D6 46  LDA $46D6,Y      ; A ← [$46D6+Y]
$4637  85 79     STA $79          ; [$0079] ← A
$4639  AE EA 42  LDX $42EA        ; X ← [cur_gun_angle $42EA]
$463C  BC 9D 46  LDY $469D,X      ; Y ← [$469D+X]
$463F  B9 D5 46  LDA $46D5,Y      ; A ← [gun_addrs $46D5+Y]
$4642  85 7A     STA $7A          ; [$007A] ← A
$4644  B9 D6 46  LDA $46D6,Y      ; A ← [$46D6+Y]
$4647  85 7B     STA $7B          ; [$007B] ← A
$4649  A0 00     LDY #$00         ; Y ← #$00
$464B  84 7C     STY $7C          ; [$007C] ← Y
$464D  A2 9D     LDX #$9D         ; X ← #$9D
RedrawGun_DrawLoop:
$464F  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4652  85 77     STA $77          ; [$0077] ← A
$4654  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4657  85 76     STA $76          ; [$0076] ← A
$4659  A4 7C     LDY $7C          ; Y ← [$007C]
$465B  B1 78     LDA ($78),Y      ; A ← [($78)+Y]
$465D  51 7A     EOR ($7A),Y      ; A ← A ^ [($7A)+Y]
$465F  E6 7C     INC $7C          ; [$007C] ← [$007C]+1
$4661  A0 11     LDY #$11         ; Y ← #$11
$4663  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$4665  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4667  A4 7C     LDY $7C          ; Y ← [$007C]
$4669  B1 78     LDA ($78),Y      ; A ← [($78)+Y]
$466B  51 7A     EOR ($7A),Y      ; A ← A ^ [($7A)+Y]
$466D  E6 7C     INC $7C          ; [$007C] ← [$007C]+1
$466F  A0 12     LDY #$12         ; Y ← #$12
$4671  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$4673  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4675  A4 7C     LDY $7C          ; Y ← [$007C]
$4677  B1 78     LDA ($78),Y      ; A ← [($78)+Y]
$4679  51 7A     EOR ($7A),Y      ; A ← A ^ [($7A)+Y]
$467B  E6 7C     INC $7C          ; [$007C] ← [$007C]+1
$467D  A0 13     LDY #$13         ; Y ← #$13
$467F  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$4681  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4683  A4 7C     LDY $7C          ; Y ← [$007C]
$4685  B1 78     LDA ($78),Y      ; A ← [($78)+Y]
$4687  51 7A     EOR ($7A),Y      ; A ← A ^ [($7A)+Y]
$4689  E6 7C     INC $7C          ; [$007C] ← [$007C]+1
$468B  A0 14     LDY #$14         ; Y ← #$14
$468D  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$468F  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4691  E8        INX              ; X ← X+1
$4692  E0 A9     CPX #$A9         ; 比较 X 与 #$A9
$4694  90 B9     BCC $464F        ; 若 C=0 则跳转 RedrawGun_DrawLoop
$4696  AD EA 42  LDA $42EA        ; A ← [cur_gun_angle $42EA]
$4699  8D E9 42  STA $42E9        ; [old_gun_angle $42E9] ← A
RedrawGun_Return:
$469C  60        RTS              ; 返回
$469D  26 00 00 02 02 02 04 04  .byte $26,$00,$00,$02,$02,$02,$04,$04
$46A5  04 06 06 06 08 08 08 0A  .byte $04,$06,$06,$06,$08,$08,$08,$0A
$46AD  0A 0A 0C 0C 0C 0E 0E 0E  .byte $0A,$0A,$0C,$0C,$0C,$0E,$0E,$0E
$46B5  10 10 10 12 12 12 14 14  .byte $10,$10,$10,$12,$12,$12,$14,$14
$46BD  14 16 16 16 18 18 18 1A  .byte $14,$16,$16,$16,$18,$18,$18,$1A
$46C5  1A 1A 1C 1C 1C 1E 1E 1E  .byte $1A,$1A,$1C,$1C,$1C,$1E,$1E,$1E
$46CD  20 20 20 22 22 22 24 24  .byte $20,$20,$20,$22,$22,$22,$24,$24 ; "   """$$"

gun_addrs:
$46D5  2D 47 5D 47 8D 47 BD 47  .byte $2D,$47,$5D,$47,$8D,$47,$BD,$47 ; 炮塔角度 → 精灵位图地址表  "-G]G"
$46DD  ED 47 1D 48 4D 48 7D 48  .byte $ED,$47,$1D,$48,$4D,$48,$7D,$48 ; "HMH}H"
$46E5  AD 48 DD 48 0D 49 3D 49  .byte $AD,$48,$DD,$48,$0D,$49,$3D,$49 ; "-H]H"
$46ED  6D 49 9D 49 CD 49 FD 49  .byte $6D,$49,$9D,$49,$CD,$49,$FD,$49 ; "IMI}I"
$46F5  2D 4A 5D 4A 8D 4A FD 46  .byte $2D,$4A,$5D,$4A,$8D,$4A,$FD,$46 ; "-J]J"

gun_erase:
$46FD  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 炮塔擦除掩码
$4705  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$470D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4715  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$471D  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4725  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00

gun_img_00:
$472D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_00
$4735  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$473D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4745  80 80 80 80 80 A0 85 80  .byte $80,$80,$80,$80,$80,$A0,$85,$80
$474D  80 A8 F5 BF 80 A8 D5 FF  .byte $80,$A8,$F5,$BF,$80,$A8,$D5,$FF
$4755  80 AA D5 FF 80 AA D5 BF  .byte $80,$AA,$D5,$FF,$80,$AA,$D5,$BF

gun_img_01:
$475D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_01
$4765  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$476D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4775  80 80 80 BE 80 A0 F5 FF  .byte $80,$80,$80,$BE,$80,$A0,$F5,$FF
$477D  80 A8 F5 FF 80 A8 D5 BF  .byte $80,$A8,$F5,$FF,$80,$A8,$D5,$BF
$4785  80 AA D5 83 80 AA D5 80  .byte $80,$AA,$D5,$83,$80,$AA,$D5,$80

gun_img_02:
$478D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_02
$4795  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$479D  80 80 80 A0 80 80 80 FC  .byte $80,$80,$80,$A0,$80,$80,$80,$FC
$47A5  80 80 C0 FF 80 A0 F5 FF  .byte $80,$80,$C0,$FF,$80,$A0,$F5,$FF
$47AD  80 A8 F5 9F 80 A8 D5 83  .byte $80,$A8,$F5,$9F,$80,$A8,$D5,$83
$47B5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_03:
$47BD  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_03
$47C5  80 80 80 80 80 80 80 98  .byte $80,$80,$80,$80,$80,$80,$80,$98
$47CD  80 80 80 BE 80 80 C0 BF  .byte $80,$80,$80,$BE,$80,$80,$C0,$BF
$47D5  80 80 F0 9F 80 A0 F5 87  .byte $80,$80,$F0,$9F,$80,$A0,$F5,$87
$47DD  80 A8 F5 81 80 A8 95 80  .byte $80,$A8,$F5,$81,$80,$A8,$95,$80
$47E5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_04:
$47ED  80 80 80 80 80 80 80 8C  .byte $80,$80,$80,$80,$80,$80,$80,$8C ; gun_img_04
$47F5  80 80 80 9E 80 80 80 9F  .byte $80,$80,$80,$9E,$80,$80,$80,$9F
$47FD  80 80 E0 9F 80 80 F0 8F  .byte $80,$80,$E0,$9F,$80,$80,$F0,$8F
$4805  80 80 F8 83 80 A0 F5 81  .byte $80,$80,$F8,$83,$80,$A0,$F5,$81
$480D  80 A8 B5 80 80 A8 95 80  .byte $80,$A8,$B5,$80,$80,$A8,$95,$80
$4815  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_05:
$481D  80 80 80 80 80 80 80 87  .byte $80,$80,$80,$80,$80,$80,$80,$87 ; gun_img_05
$4825  80 80 C0 8F 80 80 E0 87  .byte $80,$80,$C0,$8F,$80,$80,$E0,$87
$482D  80 80 F0 83 80 80 F8 83  .byte $80,$80,$F0,$83,$80,$80,$F8,$83
$4835  80 80 FC 81 80 A0 F5 80  .byte $80,$80,$FC,$81,$80,$A0,$F5,$80
$483D  80 A8 B5 80 80 A8 95 80  .byte $80,$A8,$B5,$80,$80,$A8,$95,$80
$4845  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_06:
$484D  80 80 80 80 80 80 F0 81  .byte $80,$80,$80,$80,$80,$80,$F0,$81 ; gun_img_06
$4855  80 80 F0 83 80 80 F8 81  .byte $80,$80,$F0,$83,$80,$80,$F8,$81
$485D  80 80 F8 81 80 80 FC 80  .byte $80,$80,$F8,$81,$80,$80,$FC,$80
$4865  80 80 FE 80 80 A0 B5 80  .byte $80,$80,$FE,$80,$80,$A0,$B5,$80
$486D  80 A8 B5 80 80 A8 95 80  .byte $80,$A8,$B5,$80,$80,$A8,$95,$80
$4875  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_07:
$487D  80 80 B8 80 80 80 FC 80  .byte $80,$80,$B8,$80,$80,$80,$FC,$80 ; gun_img_07
$4885  80 80 FC 80 80 80 BE 80  .byte $80,$80,$FC,$80,$80,$80,$BE,$80
$488D  80 80 BE 80 80 80 BE 80  .byte $80,$80,$BE,$80,$80,$80,$BE,$80
$4895  80 80 9F 80 80 A0 95 80  .byte $80,$80,$9F,$80,$80,$A0,$95,$80
$489D  80 A8 95 80 80 A8 95 80  .byte $80,$A8,$95,$80,$80,$A8,$95,$80
$48A5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_08:
$48AD  80 80 8E 80 80 80 9F 80  .byte $80,$80,$8E,$80,$80,$80,$9F,$80 ; gun_img_08
$48B5  80 80 9F 80 80 80 9F 80  .byte $80,$80,$9F,$80,$80,$80,$9F,$80
$48BD  80 C0 8F 80 80 C0 8F 80  .byte $80,$C0,$8F,$80,$80,$C0,$8F,$80
$48C5  80 C0 8F 80 80 A0 85 80  .byte $80,$C0,$8F,$80,$80,$A0,$85,$80
$48CD  80 A8 95 80 80 A8 95 80  .byte $80,$A8,$95,$80,$80,$A8,$95,$80
$48D5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_09:
$48DD  80 C0 83 80 80 E0 87 80  .byte $80,$C0,$83,$80,$80,$E0,$87,$80 ; gun_img_09
$48E5  80 E0 87 80 80 E0 87 80  .byte $80,$E0,$87,$80,$80,$E0,$87,$80
$48ED  80 E0 87 80 80 E0 87 80  .byte $80,$E0,$87,$80,$80,$E0,$87,$80
$48F5  80 E0 87 80 80 A0 85 80  .byte $80,$E0,$87,$80,$80,$A0,$85,$80
$48FD  80 A8 95 80 80 A8 95 80  .byte $80,$A8,$95,$80,$80,$A8,$95,$80
$4905  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_10:
$490D  80 F0 80 80 80 F8 81 80  .byte $80,$F0,$80,$80,$80,$F8,$81,$80 ; gun_img_10
$4915  80 F8 81 80 80 F8 81 80  .byte $80,$F8,$81,$80,$80,$F8,$81,$80
$491D  80 F0 83 80 80 F0 83 80  .byte $80,$F0,$83,$80,$80,$F0,$83,$80
$4925  80 F0 83 80 80 A0 85 80  .byte $80,$F0,$83,$80,$80,$A0,$85,$80
$492D  80 A8 95 80 80 A8 95 80  .byte $80,$A8,$95,$80,$80,$A8,$95,$80
$4935  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_11:
$493D  80 9C 80 80 80 BE 80 80  .byte $80,$9C,$80,$80,$80,$BE,$80,$80 ; gun_img_11
$4945  80 BE 80 80 80 FC 80 80  .byte $80,$BE,$80,$80,$80,$FC,$80,$80
$494D  80 FC 80 80 80 FC 80 80  .byte $80,$FC,$80,$80,$80,$FC,$80,$80
$4955  80 F8 81 80 80 A8 85 80  .byte $80,$F8,$81,$80,$80,$A8,$85,$80
$495D  80 A8 95 80 80 A8 95 80  .byte $80,$A8,$95,$80,$80,$A8,$95,$80
$4965  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_12:
$496D  80 80 80 80 80 8F 80 80  .byte $80,$80,$80,$80,$80,$8F,$80,$80 ; gun_img_12
$4975  C0 8F 80 80 80 9F 80 80  .byte $C0,$8F,$80,$80,$80,$9F,$80,$80
$497D  80 9F 80 80 80 BE 80 80  .byte $80,$9F,$80,$80,$80,$BE,$80,$80
$4985  80 FE 80 80 80 AC 85 80  .byte $80,$FE,$80,$80,$80,$AC,$85,$80
$498D  80 AC 95 80 80 A8 95 80  .byte $80,$AC,$95,$80,$80,$A8,$95,$80
$4995  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_13:
$499D  80 80 80 80 E0 81 80 80  .byte $80,$80,$80,$80,$E0,$81,$80,$80 ; gun_img_13
$49A5  F0 83 80 80 E0 87 80 80  .byte $F0,$83,$80,$80,$E0,$87,$80,$80
$49AD  C0 8F 80 80 C0 9F 80 80  .byte $C0,$8F,$80,$80,$C0,$9F,$80,$80
$49B5  80 BF 80 80 80 AE 85 80  .byte $80,$BF,$80,$80,$80,$AE,$85,$80
$49BD  80 AC 95 80 80 A8 95 80  .byte $80,$AC,$95,$80,$80,$A8,$95,$80
$49C5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_14:
$49CD  80 80 80 80 B0 80 80 80  .byte $80,$80,$80,$80,$B0,$80,$80,$80 ; gun_img_14
$49D5  F8 80 80 80 F8 81 80 80  .byte $F8,$80,$80,$80,$F8,$81,$80,$80
$49DD  F8 87 80 80 F0 8F 80 80  .byte $F8,$87,$80,$80,$F0,$8F,$80,$80
$49E5  C0 9F 80 80 80 AF 85 80  .byte $C0,$9F,$80,$80,$80,$AF,$85,$80
$49ED  80 AC 95 80 80 A8 95 80  .byte $80,$AC,$95,$80,$80,$A8,$95,$80
$49F5  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_15:
$49FD  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_15
$4A05  80 80 80 80 98 80 80 80  .byte $80,$80,$80,$80,$98,$80,$80,$80
$4A0D  FC 80 80 80 FC 83 80 80  .byte $FC,$80,$80,$80,$FC,$83,$80,$80
$4A15  F8 8F 80 80 E0 AF 85 80  .byte $F8,$8F,$80,$80,$E0,$AF,$85,$80
$4A1D  80 AF 95 80 80 A8 95 80  .byte $80,$AF,$95,$80,$80,$A8,$95,$80
$4A25  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_16:
$4A2D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_16
$4A35  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4A3D  84 80 80 80 BE 80 80 80  .byte $84,$80,$80,$80,$BE,$80,$80,$80
$4A45  FE 83 80 80 FE AF 85 80  .byte $FE,$83,$80,$80,$FE,$AF,$85,$80
$4A4D  F8 AF 95 80 C0 AB 95 80  .byte $F8,$AF,$95,$80,$C0,$AB,$95,$80
$4A55  80 AA D5 80 80 AA D5 80  .byte $80,$AA,$D5,$80,$80,$AA,$D5,$80

gun_img_17:
$4A5D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_17
$4A65  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4A6D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4A75  FC 80 80 80 FE AF 85 80  .byte $FC,$80,$80,$80,$FE,$AF,$85,$80
$4A7D  FE AF 95 80 FC AB 95 80  .byte $FE,$AF,$95,$80,$FC,$AB,$95,$80
$4A85  C0 AB D5 80 80 AA D5 80  .byte $C0,$AB,$D5,$80,$80,$AA,$D5,$80

gun_img_18:
$4A8D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80 ; gun_img_18
$4A95  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4A9D  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4AA5  80 80 80 80 80 A0 85 80  .byte $80,$80,$80,$80,$80,$A0,$85,$80
$4AAD  FC AF 95 80 FE AB 95 80  .byte $FC,$AF,$95,$80,$FE,$AB,$95,$80
$4AB5  FE AB D5 80 FC AB D5 80  .byte $FE,$AB,$D5,$80,$FC,$AB,$D5,$80
$4ABD  00                       .byte $00

; ── $4ABE  update_paras  [para] ──
; Advance parachutes, handle landing/collateral, erase old sprites (hand-written JS).

update_paras:
$4ABE  A2 00     LDX #$00         ; X ← #$00
$4AC0  86 78     STX $78          ; [$0078] ← X
UpdateParas_ParaLoop:
$4AC2  A6 78     LDX $78          ; X ← [$0078]
$4AC4  BD 6E 43  LDA $436E,X      ; A ← [para_old_status $436E+X]
$4AC7  85 7A     STA $7A          ; [$007A] ← A
$4AC9  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$4ACC  85 7B     STA $7B          ; [$007B] ← A
$4ACE  BD 70 43  LDA $4370,X      ; A ← [para_ypos $4370+X]
$4AD1  85 7D     STA $7D          ; [$007D] ← A
$4AD3  BD 71 43  LDA $4371,X      ; A ← [para_old_ypos $4371+X]
$4AD6  85 7C     STA $7C          ; [$007C] ← A
$4AD8  BD 70 43  LDA $4370,X      ; A ← [para_ypos $4370+X]
$4ADB  9D 71 43  STA $4371,X      ; [para_old_ypos $4371+X] ← A
$4ADE  BD 6D 43  LDA $436D,X      ; A ← [para_status $436D+X]
$4AE1  85 79     STA $79          ; [$0079] ← A
$4AE3  9D 6E 43  STA $436E,X      ; [para_old_status $436E+X] ← A
$4AE6  D0 03     BNE $4AEB        ; 若 Z=0 则跳转 L_4AEB
$4AE8  4C 7A 4B  JMP $4B7A        ; 跳转 UpdateParas_EraseOld
L_4AEB:
$4AEB  30 08     BMI $4AF5        ; 若 N=1 则跳转 UpdateParas_FreeFall
$4AED  18        CLC              ; 清进位 C
$4AEE  A5 7D     LDA $7D          ; A ← [$007D]
$4AF0  69 01     ADC #$01         ; A ← A + #$01 + C
$4AF2  4C 01 4B  JMP $4B01        ; 跳转 UpdateParas_Comm
UpdateParas_FreeFall:
$4AF5  C9 FF     CMP #$FF         ; 比较 A 与 #$FF
$4AF7  F0 03     BEQ $4AFC        ; 若 Z=1 则跳转 UpdateParas_NoDec
$4AF9  DE 6D 43  DEC $436D,X      ; [para_status $436D+X] ← [para_status $436D+X]-1
UpdateParas_NoDec:
$4AFC  18        CLC              ; 清进位 C
$4AFD  A5 7D     LDA $7D          ; A ← [$007D]
$4AFF  69 03     ADC #$03         ; A ← A + #$03 + C
UpdateParas_Comm:
$4B01  9D 70 43  STA $4370,X      ; [para_ypos $4370+X] ← A
$4B04  A4 7B     LDY $7B          ; Y ← [$007B]
$4B06  B9 E5 43  LDA $43E5,Y      ; A ← [ground_height_0 $43E5+Y]
$4B09  A8        TAY              ; Y ← A
$4B0A  B9 4A 4D  LDA $4D4A,Y      ; A ← [para_stop_row $4D4A+Y]
$4B0D  DD 70 43  CMP $4370,X      ; 比较 A 与 [para_ypos $4370+X]
$4B10  B0 68     BCS $4B7A        ; 若 C=1 则跳转 UpdateParas_EraseOld
$4B12  85 7D     STA $7D          ; [$007D] ← A
$4B14  A9 00     LDA #$00         ; A ← #$00
$4B16  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
$4B19  9D 6E 43  STA $436E,X      ; [para_old_status $436E+X] ← A
$4B1C  A6 7B     LDX $7B          ; X ← [$007B]
$4B1E  A5 79     LDA $79          ; A ← [$0079]
$4B20  10 49     BPL $4B6B        ; 若 N=0 则跳转 UpdateParas_SafeLanding
$4B22  BD E5 43  LDA $43E5,X      ; A ← [ground_height_0 $43E5+X]
$4B25  F0 27     BEQ $4B4E        ; 若 Z=1 则跳转 UpdateParas_NoCollateral
$4B27  E0 10     CPX #$10         ; 比较 X 与 #$10
$4B29  F0 23     BEQ $4B4E        ; 若 Z=1 则跳转 UpdateParas_NoCollateral
$4B2B  E0 15     CPX #$15         ; 比较 X 与 #$15
$4B2D  F0 1F     BEQ $4B4E        ; 若 Z=1 则跳转 UpdateParas_NoCollateral
$4B2F  DE E5 43  DEC $43E5,X      ; [ground_height_0 $43E5+X] ← [ground_height_0 $43E5+X]-1
$4B32  A8        TAY              ; Y ← A
$4B33  88        DEY              ; Y ← Y-1
$4B34  A9 01     LDA #$01         ; A ← #$01
$4B36  85 7E     STA $7E          ; [$007E] ← A
$4B38  BE 4A 4D  LDX $4D4A,Y      ; X ← [para_stop_row $4D4A+Y]
$4B3B  A4 7B     LDY $7B          ; Y ← [$007B]
$4B3D  20 CB 4B  JSR $4BCB        ; 调用 draw_para_no_chute
$4B40  A2 00     LDX #$00         ; X ← #$00
$4B42  A9 02     LDA #$02         ; A ← #$02
$4B44  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$4B47  A6 78     LDX $78          ; X ← [$0078]
$4B49  A9 00     LDA #$00         ; A ← #$00
$4B4B  20 36 4D  JSR $4D36        ; 调用 explode_para
UpdateParas_NoCollateral:
$4B4E  A9 07     LDA #$07         ; A ← #$07
$4B50  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
$4B53  A6 78     LDX $78          ; X ← [$0078]
$4B55  A9 00     LDA #$00         ; A ← #$00
$4B57  8D D6 6C  STA $6CD6        ; [sound_event_ctr $6CD6] ← A
$4B5A  20 36 4D  JSR $4D36        ; 调用 explode_para
$4B5D  A2 00     LDX #$00         ; X ← #$00
$4B5F  A9 02     LDA #$02         ; A ← #$02
$4B61  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$4B64  A9 00     LDA #$00         ; A ← #$00
$4B66  85 79     STA $79          ; [$0079] ← A
$4B68  4C 7A 4B  JMP $4B7A        ; 跳转 UpdateParas_EraseOld
UpdateParas_SafeLanding:
$4B6B  A9 00     LDA #$00         ; A ← #$00
$4B6D  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
$4B70  8D D6 6C  STA $6CD6        ; [sound_event_ctr $6CD6] ← A
$4B73  FE E5 43  INC $43E5,X      ; [ground_height_0 $43E5+X] ← [ground_height_0 $43E5+X]+1
$4B76  A9 FF     LDA #$FF         ; A ← #$FF
$4B78  85 79     STA $79          ; [$0079] ← A
UpdateParas_EraseOld:
$4B7A  A9 01     LDA #$01         ; A ← #$01
$4B7C  85 7E     STA $7E          ; [$007E] ← A
$4B7E  A4 7B     LDY $7B          ; Y ← [$007B]
$4B80  A6 7C     LDX $7C          ; X ← [$007C]
$4B82  A5 7A     LDA $7A          ; A ← [$007A]
$4B84  F0 0E     BEQ $4B94        ; 若 Z=1 则跳转 UpdateParas_NoErase
$4B86  10 06     BPL $4B8E        ; 若 N=0 则跳转 UpdateParas_HasChute_4B8E
$4B88  20 CB 4B  JSR $4BCB        ; 调用 draw_para_no_chute
$4B8B  4C 97 4B  JMP $4B97        ; 跳转 UpdateParas_Cont
UpdateParas_HasChute_4B8E:
$4B8E  20 E0 4B  JSR $4BE0        ; 调用 L_4BE0
$4B91  4C 97 4B  JMP $4B97        ; 跳转 UpdateParas_Cont
UpdateParas_NoErase:
$4B94  20 C3 4B  JSR $4BC3        ; 调用 delay_168
UpdateParas_Cont:
$4B97  A9 00     LDA #$00         ; A ← #$00
$4B99  85 7E     STA $7E          ; [$007E] ← A
$4B9B  A4 7B     LDY $7B          ; Y ← [$007B]
$4B9D  A6 7D     LDX $7D          ; X ← [$007D]
$4B9F  A5 79     LDA $79          ; A ← [$0079]
$4BA1  F0 0E     BEQ $4BB1        ; 若 Z=1 则跳转 UpdateParas_Inactive
$4BA3  10 06     BPL $4BAB        ; 若 N=0 则跳转 UpdateParas_HasChute_4BAB
$4BA5  20 CB 4B  JSR $4BCB        ; 调用 draw_para_no_chute
$4BA8  4C B4 4B  JMP $4BB4        ; 跳转 UpdateParas_Next
UpdateParas_HasChute_4BAB:
$4BAB  20 E0 4B  JSR $4BE0        ; 调用 L_4BE0
$4BAE  4C B4 4B  JMP $4BB4        ; 跳转 UpdateParas_Next
UpdateParas_Inactive:
$4BB1  20 C3 4B  JSR $4BC3        ; 调用 delay_168
UpdateParas_Next:
$4BB4  A5 78     LDA $78          ; A ← [$0078]
$4BB6  18        CLC              ; 清进位 C
$4BB7  69 05     ADC #$05         ; A ← A + #$05 + C
$4BB9  85 78     STA $78          ; [$0078] ← A
$4BBB  C9 28     CMP #$28         ; 比较 A 与 #$28
$4BBD  B0 03     BCS $4BC2        ; 若 C=1 则跳转 UpdateParas_Return
$4BBF  4C C2 4A  JMP $4AC2        ; 跳转 UpdateParas_ParaLoop
UpdateParas_Return:
$4BC2  60        RTS              ; 返回

; ── $4BC3  delay_168  [para] ──
; Short busy-wait used around para drawing (hand-written JS).

delay_168:
$4BC3  A2 12     LDX #$12         ; X ← #$12
Delay168_Loop:
$4BC5  CA        DEX              ; X ← X-1
$4BC6  E8        INX              ; X ← X+1
$4BC7  CA        DEX              ; X ← X-1
$4BC8  D0 FB     BNE $4BC5        ; 若 Z=0 则跳转 Delay168_Loop
$4BCA  60        RTS              ; 返回

; ── $4BCB  draw_para_no_chute  [para] ──
; Draw a falling paratrooper without a chute (hand-written JS).

draw_para_no_chute:
$4BCB  E8        INX              ; X ← X+1
$4BCC  E8        INX              ; X ← X+1
$4BCD  E8        INX              ; X ← X+1
$4BCE  E8        INX              ; X ← X+1
$4BCF  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4BD2  85 77     STA $77          ; [$0077] ← A
$4BD4  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4BD7  85 76     STA $76          ; [$0076] ← A
$4BD9  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4BDB  49 08     EOR #$08         ; A ← A ^ #$08
$4BDD  4C 32 4C  JMP $4C32        ; 跳转 draw_para_body
L_4BE0:
$4BE0  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4BE3  85 77     STA $77          ; [$0077] ← A
$4BE5  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4BE8  85 76     STA $76          ; [$0076] ← A
$4BEA  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4BEC  49 1C     EOR #$1C         ; A ← A ^ #$1C
$4BEE  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4BF0  E8        INX              ; X ← X+1
$4BF1  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4BF4  85 77     STA $77          ; [$0077] ← A
$4BF6  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4BF9  85 76     STA $76          ; [$0076] ← A
$4BFB  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4BFD  49 3E     EOR #$3E         ; A ← A ^ #$3E
$4BFF  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C01  E8        INX              ; X ← X+1
$4C02  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C05  85 77     STA $77          ; [$0077] ← A
$4C07  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C0A  85 76     STA $76          ; [$0076] ← A
$4C0C  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C0E  49 7F     EOR #$7F         ; A ← A ^ #$7F
$4C10  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C12  E8        INX              ; X ← X+1
$4C13  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C16  85 77     STA $77          ; [$0077] ← A
$4C18  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C1B  85 76     STA $76          ; [$0076] ← A
$4C1D  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C1F  49 41     EOR #$41         ; A ← A ^ #$41
$4C21  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C23  E8        INX              ; X ← X+1
$4C24  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C27  85 77     STA $77          ; [$0077] ← A
$4C29  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C2C  85 76     STA $76          ; [$0076] ← A
$4C2E  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C30  49 2A     EOR #$2A         ; A ← A ^ #$2A

; ── $4C32  draw_para_body  [para] ──
; Draw chute/body and test the four body quadrants (hand-written JS).

draw_para_body:
$4C32  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C34  E8        INX              ; X ← X+1
$4C35  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C38  85 77     STA $77          ; [$0077] ← A
$4C3A  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C3D  85 76     STA $76          ; [$0076] ← A
$4C3F  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C41  49 3E     EOR #$3E         ; A ← A ^ #$3E
$4C43  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C45  E8        INX              ; X ← X+1
$4C46  A5 7E     LDA $7E          ; A ← [$007E]
$4C48  F0 44     BEQ $4C8E        ; 若 Z=1 则跳转 DrawParaBody_DrawAndCheck
$4C4A  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C4D  85 77     STA $77          ; [$0077] ← A
$4C4F  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C52  85 76     STA $76          ; [$0076] ← A
$4C54  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C56  49 5D     EOR #$5D         ; A ← A ^ #$5D
$4C58  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C5A  E8        INX              ; X ← X+1
$4C5B  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C5E  85 77     STA $77          ; [$0077] ← A
$4C60  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C63  85 76     STA $76          ; [$0076] ← A
$4C65  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C67  49 1C     EOR #$1C         ; A ← A ^ #$1C
$4C69  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C6B  E8        INX              ; X ← X+1
$4C6C  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C6F  85 77     STA $77          ; [$0077] ← A
$4C71  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C74  85 76     STA $76          ; [$0076] ← A
$4C76  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C78  49 14     EOR #$14         ; A ← A ^ #$14
$4C7A  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C7C  E8        INX              ; X ← X+1
$4C7D  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C80  85 77     STA $77          ; [$0077] ← A
$4C82  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C85  85 76     STA $76          ; [$0076] ← A
$4C87  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C89  49 22     EOR #$22         ; A ← A ^ #$22
$4C8B  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4C8D  60        RTS              ; 返回
DrawParaBody_DrawAndCheck:
$4C8E  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4C91  85 77     STA $77          ; [$0077] ← A
$4C93  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4C96  85 76     STA $76          ; [$0076] ← A
$4C98  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4C9A  F0 03     BEQ $4C9F        ; 若 Z=1 则跳转 DrawParaBody_NoColl1
$4C9C  20 E6 4C  JSR $4CE6        ; 调用 check_fall_hit
DrawParaBody_NoColl1:
$4C9F  49 5D     EOR #$5D         ; A ← A ^ #$5D
$4CA1  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4CA3  E8        INX              ; X ← X+1
$4CA4  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4CA7  85 77     STA $77          ; [$0077] ← A
$4CA9  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4CAC  85 76     STA $76          ; [$0076] ← A
$4CAE  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4CB0  F0 03     BEQ $4CB5        ; 若 Z=1 则跳转 DrawParaBody_NoColl2
$4CB2  20 E6 4C  JSR $4CE6        ; 调用 check_fall_hit
DrawParaBody_NoColl2:
$4CB5  49 1C     EOR #$1C         ; A ← A ^ #$1C
$4CB7  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4CB9  E8        INX              ; X ← X+1
$4CBA  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4CBD  85 77     STA $77          ; [$0077] ← A
$4CBF  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4CC2  85 76     STA $76          ; [$0076] ← A
$4CC4  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4CC6  F0 03     BEQ $4CCB        ; 若 Z=1 则跳转 DrawParaBody_NoColl3
$4CC8  20 E6 4C  JSR $4CE6        ; 调用 check_fall_hit
DrawParaBody_NoColl3:
$4CCB  49 14     EOR #$14         ; A ← A ^ #$14
$4CCD  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4CCF  E8        INX              ; X ← X+1
$4CD0  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$4CD3  85 77     STA $77          ; [$0077] ← A
$4CD5  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$4CD8  85 76     STA $76          ; [$0076] ← A
$4CDA  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$4CDC  F0 03     BEQ $4CE1        ; 若 Z=1 则跳转 DrawParaBody_NoColl4
$4CDE  20 E6 4C  JSR $4CE6        ; 调用 check_fall_hit
DrawParaBody_NoColl4:
$4CE1  49 22     EOR #$22         ; A ← A ^ #$22
$4CE3  91 76     STA ($76),Y      ; [($76)+Y] ← A
$4CE5  60        RTS              ; 返回

; ── $4CE6  check_fall_hit  [para] ──
; Collision test for a falling para against the gun/ground (hand-written JS).

check_fall_hit:
$4CE6  48        PHA              ; 压栈 A
$4CE7  8A        TXA              ; A ← X
$4CE8  48        PHA              ; 压栈 A
$4CE9  A2 00     LDX #$00         ; X ← #$00
$4CEB  86 7F     STX $7F          ; [$007F] ← X
CheckFallHit_Loop:
$4CED  A6 7F     LDX $7F          ; X ← [$007F]
$4CEF  BD 6D 43  LDA $436D,X      ; A ← [para_status $436D+X]
$4CF2  1D 6E 43  ORA $436E,X      ; A ← A | [para_old_status $436E+X]
$4CF5  F0 30     BEQ $4D27        ; 若 Z=1 则跳转 CheckFallHit_Next
$4CF7  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$4CFA  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$4CFC  D0 29     BNE $4D27        ; 若 Z=0 则跳转 CheckFallHit_Next
$4CFE  E4 78     CPX $78          ; 比较 X 与 [$0078]
$4D00  F0 25     BEQ $4D27        ; 若 Z=1 则跳转 CheckFallHit_Next
$4D02  A5 7D     LDA $7D          ; A ← [$007D]
$4D04  18        CLC              ; 清进位 C
$4D05  69 09     ADC #$09         ; A ← A + #$09 + C
$4D07  DD 70 43  CMP $4370,X      ; 比较 A 与 [para_ypos $4370+X]
$4D0A  90 1B     BCC $4D27        ; 若 C=0 则跳转 CheckFallHit_Next
$4D0C  BD 70 43  LDA $4370,X      ; A ← [para_ypos $4370+X]
$4D0F  18        CLC              ; 清进位 C
$4D10  69 04     ADC #$04         ; A ← A + #$04 + C
$4D12  C5 7D     CMP $7D          ; 比较 A 与 [$007D]
$4D14  90 11     BCC $4D27        ; 若 C=0 则跳转 CheckFallHit_Next
$4D16  BD 6D 43  LDA $436D,X      ; A ← [para_status $436D+X]
$4D19  C9 FF     CMP #$FF         ; 比较 A 与 #$FF
$4D1B  F0 0A     BEQ $4D27        ; 若 Z=1 则跳转 CheckFallHit_Next
$4D1D  A9 FF     LDA #$FF         ; A ← #$FF
$4D1F  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
$4D22  A9 01     LDA #$01         ; A ← #$01
$4D24  20 36 4D  JSR $4D36        ; 调用 explode_para
CheckFallHit_Next:
$4D27  A5 7F     LDA $7F          ; A ← [$007F]
$4D29  18        CLC              ; 清进位 C
$4D2A  69 05     ADC #$05         ; A ← A + #$05 + C
$4D2C  85 7F     STA $7F          ; [$007F] ← A
$4D2E  C9 28     CMP #$28         ; 比较 A 与 #$28
$4D30  90 BB     BCC $4CED        ; 若 C=0 则跳转 CheckFallHit_Loop
$4D32  68        PLA              ; 出栈 → A
$4D33  AA        TAX              ; X ← A
$4D34  68        PLA              ; 出栈 → A
$4D35  60        RTS              ; 返回

; ── $4D36  explode_para  [para] ──
; Turn a hit para into shrapnel and score (hand-written JS).

explode_para:
$4D36  48        PHA              ; 压栈 A
$4D37  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$4D3A  48        PHA              ; 压栈 A
$4D3B  A9 00     LDA #$00         ; A ← #$00
$4D3D  48        PHA              ; 压栈 A
$4D3E  BD 70 43  LDA $4370,X      ; A ← [para_ypos $4370+X]
$4D41  48        PHA              ; 压栈 A
$4D42  A9 00     LDA #$00         ; A ← #$00
$4D44  48        PHA              ; 压栈 A
$4D45  48        PHA              ; 压栈 A
$4D46  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$4D49  60        RTS              ; 返回

para_stop_row:
$4D4A  B4 AF AA A5 A0 9B 96 91  .byte $B4,$AF,$AA,$A5,$A0,$9B,$96,$91 ; 伞兵停止行  "4/*%"
$4D52  8C 87 82 7D 01 02 04 08  .byte $8C,$87,$82,$7D,$01,$02,$04,$08
$4D5A  10 20 40 80              .byte $10,$20,$40,$80

hires_addr_hi:
$4D5E  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; HIRES 行地址高字节表（160 行）  " $(,048<"
$4D66  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; " $(,048<"
$4D6E  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4D76  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4D7E  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4D86  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4D8E  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"
$4D96  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"
$4D9E  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; " $(,048<"
$4DA6  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; " $(,048<"
$4DAE  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4DB6  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4DBE  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4DC6  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4DCE  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"
$4DD6  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"
$4DDE  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; " $(,048<"
$4DE6  20 24 28 2C 30 34 38 3C  .byte $20,$24,$28,$2C,$30,$34,$38,$3C ; " $(,048<"
$4DEE  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4DF6  21 25 29 2D 31 35 39 3D  .byte $21,$25,$29,$2D,$31,$35,$39,$3D ; "!%)-159="
$4DFE  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4E06  22 26 2A 2E 32 36 3A 3E  .byte $22,$26,$2A,$2E,$32,$36,$3A,$3E ; ""&*.26:>"
$4E0E  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"
$4E16  23 27 2B 2F 33 37 3B 3F  .byte $23,$27,$2B,$2F,$33,$37,$3B,$3F ; "#'+/37;?"

hires_addr_lo:
$4E1E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; HIRES 行地址低字节表（160 行）
$4E26  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4E2E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4E36  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4E3E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4E46  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4E4E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$4E56  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$4E5E  28 28 28 28 28 28 28 28  .byte $28,$28,$28,$28,$28,$28,$28,$28 ; "(((((((("
$4E66  A8 A8 A8 A8 A8 A8 A8 A8  .byte $A8,$A8,$A8,$A8,$A8,$A8,$A8,$A8 ; "(((((((("
$4E6E  28 28 28 28 28 28 28 28  .byte $28,$28,$28,$28,$28,$28,$28,$28 ; "(((((((("
$4E76  A8 A8 A8 A8 A8 A8 A8 A8  .byte $A8,$A8,$A8,$A8,$A8,$A8,$A8,$A8 ; "(((((((("
$4E7E  28 28 28 28 28 28 28 28  .byte $28,$28,$28,$28,$28,$28,$28,$28 ; "(((((((("
$4E86  A8 A8 A8 A8 A8 A8 A8 A8  .byte $A8,$A8,$A8,$A8,$A8,$A8,$A8,$A8 ; "(((((((("
$4E8E  28 28 28 28 28 28 28 28  .byte $28,$28,$28,$28,$28,$28,$28,$28 ; "(((((((("
$4E96  A8 A8 A8 A8 A8 A8 A8 A8  .byte $A8,$A8,$A8,$A8,$A8,$A8,$A8,$A8 ; "(((((((("
$4E9E  50 50 50 50 50 50 50 50  .byte $50,$50,$50,$50,$50,$50,$50,$50 ; "PPPPPPPP"
$4EA6  D0 D0 D0 D0 D0 D0 D0 D0  .byte $D0,$D0,$D0,$D0,$D0,$D0,$D0,$D0 ; "PPPPPPPP"
$4EAE  50 50 50 50 50 50 50 50  .byte $50,$50,$50,$50,$50,$50,$50,$50 ; "PPPPPPPP"
$4EB6  D0 D0 D0 D0 D0 D0 D0 D0  .byte $D0,$D0,$D0,$D0,$D0,$D0,$D0,$D0 ; "PPPPPPPP"
$4EBE  50 50 50 50 50 50 50 50  .byte $50,$50,$50,$50,$50,$50,$50,$50 ; "PPPPPPPP"
$4EC6  D0 D0 D0 D0 D0 D0 D0 D0  .byte $D0,$D0,$D0,$D0,$D0,$D0,$D0,$D0 ; "PPPPPPPP"
$4ECE  50 50 50 50 50 50 50 50  .byte $50,$50,$50,$50,$50,$50,$50,$50 ; "PPPPPPPP"
$4ED6  D0 D0 D0 D0 D0 D0 D0 D0  .byte $D0,$D0,$D0,$D0,$D0,$D0,$D0,$D0 ; "PPPPPPPP"

xc_to_byte:
$4EDE  01 01 01 01 01 01 01 02  .byte $01,$01,$01,$01,$01,$01,$01,$02 ; X 坐标 → HIRES 字节偏移
$4EE6  02 02 02 02 02 02 03 03  .byte $02,$02,$02,$02,$02,$02,$03,$03
$4EEE  03 03 03 03 03 04 04 04  .byte $03,$03,$03,$03,$03,$04,$04,$04
$4EF6  04 04 04 04 05 05 05 05  .byte $04,$04,$04,$04,$05,$05,$05,$05
$4EFE  05 05 05 06 06 06 06 06  .byte $05,$05,$05,$06,$06,$06,$06,$06
$4F06  06 06 07 07 07 07 07 07  .byte $06,$06,$07,$07,$07,$07,$07,$07
$4F0E  07 08 08 08 08 08 08 08  .byte $07,$08,$08,$08,$08,$08,$08,$08
$4F16  09 09 09 09 09 09 09 0A  .byte $09,$09,$09,$09,$09,$09,$09,$0A
$4F1E  0A 0A 0A 0A 0A 0A 0B 0B  .byte $0A,$0A,$0A,$0A,$0A,$0A,$0B,$0B
$4F26  0B 0B 0B 0B 0B 0C 0C 0C  .byte $0B,$0B,$0B,$0B,$0B,$0C,$0C,$0C
$4F2E  0C 0C 0C 0C 0D 0D 0D 0D  .byte $0C,$0C,$0C,$0C,$0D,$0D,$0D,$0D
$4F36  0D 0D 0D 0E 0E 0E 0E 0E  .byte $0D,$0D,$0D,$0E,$0E,$0E,$0E,$0E
$4F3E  0E 0E 0F 0F 0F 0F 0F 0F  .byte $0E,$0E,$0F,$0F,$0F,$0F,$0F,$0F
$4F46  0F 10 10 10 10 10 10 10  .byte $0F,$10,$10,$10,$10,$10,$10,$10
$4F4E  11 11 11 11 11 11 11 12  .byte $11,$11,$11,$11,$11,$11,$11,$12
$4F56  12 12 12 12 12 12 13 13  .byte $12,$12,$12,$12,$12,$12,$13,$13
$4F5E  13 13 13 13 13 14 14 14  .byte $13,$13,$13,$13,$13,$14,$14,$14
$4F66  14 14 14 14 15 15 15 15  .byte $14,$14,$14,$14,$15,$15,$15,$15
$4F6E  15 15 15 16 16 16 16 16  .byte $15,$15,$15,$16,$16,$16,$16,$16
$4F76  16 16 17 17 17 17 17 17  .byte $16,$16,$17,$17,$17,$17,$17,$17
$4F7E  17 18 18 18 18 18 18 18  .byte $17,$18,$18,$18,$18,$18,$18,$18
$4F86  19 19 19 19 19 19 19 1A  .byte $19,$19,$19,$19,$19,$19,$19,$1A
$4F8E  1A 1A 1A 1A 1A 1A 1B 1B  .byte $1A,$1A,$1A,$1A,$1A,$1A,$1B,$1B
$4F96  1B 1B 1B 1B 1B 1C 1C 1C  .byte $1B,$1B,$1B,$1B,$1B,$1C,$1C,$1C
$4F9E  1C 1C 1C 1C 1D 1D 1D 1D  .byte $1C,$1C,$1C,$1C,$1D,$1D,$1D,$1D
$4FA6  1D 1D 1D 1E 1E 1E 1E 1E  .byte $1D,$1D,$1D,$1E,$1E,$1E,$1E,$1E
$4FAE  1E 1E 1F 1F 1F 1F 1F 1F  .byte $1E,$1E,$1F,$1F,$1F,$1F,$1F,$1F
$4FB6  1F 20 20 20 20 20 20 20  .byte $1F,$20,$20,$20,$20,$20,$20,$20
$4FBE  21 21 21 21 21 21 21 22  .byte $21,$21,$21,$21,$21,$21,$21,$22 ; "!!!!!!!""
$4FC6  22 22 22 22 22 22 23 23  .byte $22,$22,$22,$22,$22,$22,$23,$23 ; """""""##"
$4FCE  23 23 23 23 23 24 24 24  .byte $23,$23,$23,$23,$23,$24,$24,$24 ; "#####$$$"
$4FD6  24 24 24 24 25 25 25 25  .byte $24,$24,$24,$24,$25,$25,$25,$25 ; "$$$$%%%%"
$4FDE  25 25 25 26 26 26 26 26  .byte $25,$25,$25,$26,$26,$26,$26,$26 ; "%%%&&&&&"
$4FE6  26 26 27 27 27 27 27 27  .byte $26,$26,$27,$27,$27,$27,$27,$27 ; "&&''''''"
$4FEE  27 28 28 28 28 28 28 28  .byte $27,$28,$28,$28,$28,$28,$28,$28 ; "'((((((("

xc_to_pixel:
$4FF6  01 02 04 08 10 20 40 01  .byte $01,$02,$04,$08,$10,$20,$40,$01 ; X 坐标 → 像素掩码
$4FFE  02 04 08 10 20 40 01 02  .byte $02,$04,$08,$10,$20,$40,$01,$02
$5006  04 08 10 20 40 01 02 04  .byte $04,$08,$10,$20,$40,$01,$02,$04
$500E  08 10 20 40 01 02 04 08  .byte $08,$10,$20,$40,$01,$02,$04,$08
$5016  10 20 40 01 02 04 08 10  .byte $10,$20,$40,$01,$02,$04,$08,$10
$501E  20 40 01 02 04 08 10 20  .byte $20,$40,$01,$02,$04,$08,$10,$20
$5026  40 01 02 04 08 10 20 40  .byte $40,$01,$02,$04,$08,$10,$20,$40
$502E  01 02 04 08 10 20 40 01  .byte $01,$02,$04,$08,$10,$20,$40,$01
$5036  02 04 08 10 20 40 01 02  .byte $02,$04,$08,$10,$20,$40,$01,$02
$503E  04 08 10 20 40 01 02 04  .byte $04,$08,$10,$20,$40,$01,$02,$04
$5046  08 10 20 40 01 02 04 08  .byte $08,$10,$20,$40,$01,$02,$04,$08
$504E  10 20 40 01 02 04 08 10  .byte $10,$20,$40,$01,$02,$04,$08,$10
$5056  20 40 01 02 04 08 10 20  .byte $20,$40,$01,$02,$04,$08,$10,$20
$505E  40 01 02 04 08 10 20 40  .byte $40,$01,$02,$04,$08,$10,$20,$40
$5066  01 02 04 08 10 20 40 01  .byte $01,$02,$04,$08,$10,$20,$40,$01
$506E  02 04 08 10 20 40 01 02  .byte $02,$04,$08,$10,$20,$40,$01,$02
$5076  04 08 10 20 40 01 02 04  .byte $04,$08,$10,$20,$40,$01,$02,$04
$507E  08 10 20 40 01 02 04 08  .byte $08,$10,$20,$40,$01,$02,$04,$08
$5086  10 20 40 01 02 04 08 10  .byte $10,$20,$40,$01,$02,$04,$08,$10
$508E  20 40 01 02 04 08 10 20  .byte $20,$40,$01,$02,$04,$08,$10,$20
$5096  40 01 02 04 08 10 20 40  .byte $40,$01,$02,$04,$08,$10,$20,$40
$509E  01 02 04 08 10 20 40 01  .byte $01,$02,$04,$08,$10,$20,$40,$01
$50A6  02 04 08 10 20 40 01 02  .byte $02,$04,$08,$10,$20,$40,$01,$02
$50AE  04 08 10 20 40 01 02 04  .byte $04,$08,$10,$20,$40,$01,$02,$04
$50B6  08 10 20 40 01 02 04 08  .byte $08,$10,$20,$40,$01,$02,$04,$08
$50BE  10 20 40 01 02 04 08 10  .byte $10,$20,$40,$01,$02,$04,$08,$10
$50C6  20 40 01 02 04 08 10 20  .byte $20,$40,$01,$02,$04,$08,$10,$20
$50CE  40 01 02 04 08 10 20 40  .byte $40,$01,$02,$04,$08,$10,$20,$40
$50D6  01 02 04 08 10 20 40 01  .byte $01,$02,$04,$08,$10,$20,$40,$01
$50DE  02 04 08 10 20 40 01 02  .byte $02,$04,$08,$10,$20,$40,$01,$02
$50E6  04 08 10 20 40 01 02 04  .byte $04,$08,$10,$20,$40,$01,$02,$04
$50EE  08 10 20 40 01 02 04 08  .byte $08,$10,$20,$40,$01,$02,$04,$08
$50F6  10 20 40 01 02 04 08 10  .byte $10,$20,$40,$01,$02,$04,$08,$10
$50FE  20 40 01 02 04 08 10 20  .byte $20,$40,$01,$02,$04,$08,$10,$20
$5106  40 01 02 04 08 10 20 40  .byte $40,$01,$02,$04,$08,$10,$20,$40

; ── $510E  add_shrapnel  [shrapnel] ──
; Allocate shrapnel fragments with velocity/color from a type.

add_shrapnel:
$510E  8E E3 52  STX $52E3        ; [shrp_save_x $52E3] ← X
$5111  8C E4 52  STY $52E4        ; [shrp_save_y $52E4] ← Y
$5114  68        PLA              ; 出栈 → A
$5115  AA        TAX              ; X ← A
$5116  68        PLA              ; 出栈 → A
$5117  A8        TAY              ; Y ← A
$5118  68        PLA              ; 出栈 → A
$5119  0A        ASL A            ; A ← 左移一位
$511A  0A        ASL A            ; A ← 左移一位
$511B  0A        ASL A            ; A ← 左移一位
$511C  8D EC 52  STA $52EC        ; [$52EC] ← A
$511F  68        PLA              ; 出栈 → A
$5120  0A        ASL A            ; A ← 左移一位
$5121  0A        ASL A            ; A ← 左移一位
$5122  0A        ASL A            ; A ← 左移一位
$5123  8D EB 52  STA $52EB        ; [$52EB] ← A
$5126  68        PLA              ; 出栈 → A
$5127  8D EA 52  STA $52EA        ; [shrp_row $52EA] ← A
$512A  68        PLA              ; 出栈 → A
$512B  8D E8 52  STA $52E8        ; [shrp_col_lo $52E8] ← A
$512E  68        PLA              ; 出栈 → A
$512F  8D E9 52  STA $52E9        ; [shrp_col_hi $52E9] ← A
$5132  68        PLA              ; 出栈 → A
$5133  8D E2 52  STA $52E2        ; [shrp_type $52E2] ← A
$5136  0A        ASL A            ; A ← 左移一位
$5137  0A        ASL A            ; A ← 左移一位
$5138  0A        ASL A            ; A ← 左移一位
$5139  0A        ASL A            ; A ← 左移一位
$513A  8D E7 52  STA $52E7        ; [shrp_type_x16 $52E7] ← A
$513D  98        TYA              ; A ← Y
$513E  48        PHA              ; 压栈 A
$513F  8A        TXA              ; A ← X
$5140  48        PHA              ; 压栈 A
$5141  A9 01     LDA #$01         ; A ← #$01
$5143  8D E0 52  STA $52E0        ; [shrp_pos75 $52E0] ← A
$5146  AD E5 42  LDA $42E5        ; A ← [$42E5]
$5149  4A        LSR A            ; A ← 逻辑右移一位
$514A  29 03     AND #$03         ; A ← A & #$03
$514C  D0 05     BNE $5153        ; 若 Z=0 则跳转 AddShrapnel_Pos
$514E  A9 FF     LDA #$FF         ; A ← #$FF
$5150  8D E0 52  STA $52E0        ; [shrp_pos75 $52E0] ← A
AddShrapnel_Pos:
$5153  AC E2 52  LDY $52E2        ; Y ← [shrp_type $52E2]
$5156  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$5159  29 03     AND #$03         ; A ← A & #$03
$515B  79 D0 52  ADC $52D0,Y      ; A ← A + [shrp_count_tab $52D0+Y] + C
$515E  8D E6 52  STA $52E6        ; [$52E6] ← A
$5161  AE E5 52  LDX $52E5        ; X ← [shrp_prev_slot $52E5]
AddShrapnel_CreateLoop:
$5164  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$5167  69 7B     ADC #$7B         ; A ← A + #$7B + C
$5169  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$516C  AD E5 42  LDA $42E5        ; A ← [$42E5]
$516F  69 CF     ADC #$CF         ; A ← A + #$CF + C
$5171  8D E5 42  STA $42E5        ; [$42E5] ← A
$5174  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$5177  29 0F     AND #$0F         ; A ← A & #$0F
$5179  18        CLC              ; 清进位 C
$517A  6D E7 52  ADC $52E7        ; A ← A + [shrp_type_x16 $52E7] + C
$517D  A8        TAY              ; Y ← A
$517E  B9 6C 52  LDA $526C,Y      ; A ← [shrp_frag_type $526C+Y]
$5181  A8        TAY              ; Y ← A
$5182  A9 0F     LDA #$0F         ; A ← #$0F
$5184  85 74     STA $74          ; [$0074] ← A
AddShrapnel_Loop:
$5186  E8        INX              ; X ← X+1
$5187  E0 0E     CPX #$0E         ; 比较 X 与 #$0E
$5189  90 02     BCC $518D        ; 若 C=0 则跳转 AddShrapnel_NoWrap
$518B  A2 00     LDX #$00         ; X ← #$00
AddShrapnel_NoWrap:
$518D  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$5190  C9 03     CMP #$03         ; 比较 A 与 #$03
$5192  90 0B     BCC $519F        ; 若 C=0 则跳转 AddShrapnel_UseSlot
$5194  C6 74     DEC $74          ; [$0074] ← [$0074]-1
$5196  D0 EE     BNE $5186        ; 若 Z=0 则跳转 AddShrapnel_Loop
$5198  C0 03     CPY #$03         ; 比较 Y 与 #$03
$519A  B0 03     BCS $519F        ; 若 C=1 则跳转 AddShrapnel_UseSlot
$519C  4C 5A 52  JMP $525A        ; 跳转 AddShrapnel_Next
AddShrapnel_UseSlot:
$519F  98        TYA              ; A ← Y
$51A0  9D 96 58  STA $5896,X      ; [shrp_status $5896+X] ← A
$51A3  A8        TAY              ; Y ← A
$51A4  AD E5 42  LDA $42E5        ; A ← [$42E5]
$51A7  39 D5 52  AND $52D5,Y      ; A ← A & [shrp_vel_mask $52D5+Y]
$51AA  9D 6C 58  STA $586C,X      ; [shrp_xvel $586C+X] ← A
$51AD  AD E5 42  LDA $42E5        ; A ← [$42E5]
$51B0  2A        ROL A            ; A ← 循环左移一位
$51B1  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$51B4  6A        ROR A            ; A ← 循环右移一位
$51B5  6A        ROR A            ; A ← 循环右移一位
$51B6  6A        ROR A            ; A ← 循环右移一位
$51B7  6A        ROR A            ; A ← 循环右移一位
$51B8  39 D5 52  AND $52D5,Y      ; A ← A & [shrp_vel_mask $52D5+Y]
$51BB  9D 88 58  STA $5888,X      ; [shrp_yvel $5888+X] ← A
$51BE  AD E2 52  LDA $52E2        ; A ← [shrp_type $52E2]
$51C1  C9 03     CMP #$03         ; 比较 A 与 #$03
$51C3  90 06     BCC $51CB        ; 若 C=0 则跳转 AddShrapnel_NotBombGun
$51C5  1E 88 58  ASL $5888,X      ; [shrp_yvel $5888+X] ← 左移一位
$51C8  1E 6C 58  ASL $586C,X      ; [shrp_xvel $586C+X] ← 左移一位
AddShrapnel_NotBombGun:
$51CB  AD E9 52  LDA $52E9        ; A ← [shrp_col_hi $52E9]
$51CE  9D 5E 58  STA $585E,X      ; [shrp_xhi $585E+X] ← A
$51D1  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$51D4  4D E5 42  EOR $42E5        ; A ← A ^ [$42E5]
$51D7  48        PHA              ; 压栈 A
$51D8  AC E2 52  LDY $52E2        ; Y ← [shrp_type $52E2]
$51DB  39 C6 52  AND $52C6,Y      ; A ← A & [shrp_xpos_mask $52C6+Y]
$51DE  D9 CB 52  CMP $52CB,Y      ; 比较 A 与 [shrp_xpos_half $52CB+Y]
$51E1  B0 0C     BCS $51EF        ; 若 C=1 则跳转 AddShrapnel_DontNeg
$51E3  48        PHA              ; 压栈 A
$51E4  BD 6C 58  LDA $586C,X      ; A ← [shrp_xvel $586C+X]
$51E7  49 FF     EOR #$FF         ; A ← A ^ #$FF
$51E9  69 01     ADC #$01         ; A ← A + #$01 + C
$51EB  9D 6C 58  STA $586C,X      ; [shrp_xvel $586C+X] ← A
$51EE  68        PLA              ; 出栈 → A
AddShrapnel_DontNeg:
$51EF  18        CLC              ; 清进位 C
$51F0  6D E8 52  ADC $52E8        ; A ← A + [shrp_col_lo $52E8] + C
$51F3  4C FB 51  JMP $51FB        ; 跳转 AddShrapnel_Div7
AddShrapnel_DoDiv7:
$51F6  E9 07     SBC #$07         ; A ← A - #$07 - (1-C)
$51F8  FE 5E 58  INC $585E,X      ; [shrp_xhi $585E+X] ← [shrp_xhi $585E+X]+1
AddShrapnel_Div7:
$51FB  C9 07     CMP #$07         ; 比较 A 与 #$07
$51FD  B0 F7     BCS $51F6        ; 若 C=1 则跳转 AddShrapnel_DoDiv7
$51FF  0A        ASL A            ; A ← 左移一位
$5200  0A        ASL A            ; A ← 左移一位
$5201  0A        ASL A            ; A ← 左移一位
$5202  9D 50 58  STA $5850,X      ; [shrp_xlo_x8 $5850+X] ← A
$5205  68        PLA              ; 出栈 → A
$5206  4A        LSR A            ; A ← 逻辑右移一位
$5207  4A        LSR A            ; A ← 逻辑右移一位
$5208  4A        LSR A            ; A ← 逻辑右移一位
$5209  4A        LSR A            ; A ← 逻辑右移一位
$520A  39 BC 52  AND $52BC,Y      ; A ← A & [shrp_ypos_mask $52BC+Y]
$520D  C0 04     CPY #$04         ; 比较 Y 与 #$04
$520F  F0 05     BEQ $5216        ; 若 Z=1 则跳转 AddShrapnel_NegY
$5211  D9 C1 52  CMP $52C1,Y      ; 比较 A 与 [shrp_ypos_half $52C1+Y]
$5214  B0 0C     BCS $5222        ; 若 C=1 则跳转 AddShrapnel_PosY
AddShrapnel_NegY:
$5216  48        PHA              ; 压栈 A
$5217  BD 88 58  LDA $5888,X      ; A ← [shrp_yvel $5888+X]
$521A  49 FF     EOR #$FF         ; A ← A ^ #$FF
$521C  69 01     ADC #$01         ; A ← A + #$01 + C
$521E  9D 88 58  STA $5888,X      ; [shrp_yvel $5888+X] ← A
$5221  68        PLA              ; 出栈 → A
AddShrapnel_PosY:
$5222  18        CLC              ; 清进位 C
$5223  6D EA 52  ADC $52EA        ; A ← A + [shrp_row $52EA] + C
$5226  9D 7A 58  STA $587A,X      ; [shrp_y $587A+X] ← A
$5229  AD EB 52  LDA $52EB        ; A ← [$52EB]
$522C  18        CLC              ; 清进位 C
$522D  7D 6C 58  ADC $586C,X      ; A ← A + [shrp_xvel $586C+X] + C
$5230  9D 6C 58  STA $586C,X      ; [shrp_xvel $586C+X] ← A
$5233  AD EC 52  LDA $52EC        ; A ← [$52EC]
$5236  18        CLC              ; 清进位 C
$5237  7D 88 58  ADC $5888,X      ; A ← A + [shrp_yvel $5888+X] + C
$523A  9D 88 58  STA $5888,X      ; [shrp_yvel $5888+X] ← A
$523D  AD E0 52  LDA $52E0        ; A ← [shrp_pos75 $52E0]
$5240  F0 12     BEQ $5254        ; 若 Z=1 则跳转 AddShrapnel_ReUseColor
$5242  CE E0 52  DEC $52E0        ; [shrp_pos75 $52E0] ← [shrp_pos75 $52E0]-1
$5245  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$5248  4D E5 42  EOR $42E5        ; A ← A ^ [$42E5]
$524B  29 03     AND #$03         ; A ← A & #$03
$524D  A8        TAY              ; Y ← A
$524E  B9 DC 52  LDA $52DC,Y      ; A ← [shrp_color_sets $52DC+Y]
$5251  8D E1 52  STA $52E1        ; [shrp_color_tmp $52E1] ← A
AddShrapnel_ReUseColor:
$5254  AD E1 52  LDA $52E1        ; A ← [shrp_color_tmp $52E1]
$5257  9D A4 58  STA $58A4,X      ; [shrp_color $58A4+X] ← A
AddShrapnel_Next:
$525A  CE E6 52  DEC $52E6        ; [$52E6] ← [$52E6]-1
$525D  F0 03     BEQ $5262        ; 若 Z=1 则跳转 AddShrapnel_Done
$525F  4C 64 51  JMP $5164        ; 跳转 AddShrapnel_CreateLoop
AddShrapnel_Done:
$5262  8E E5 52  STX $52E5        ; [shrp_prev_slot $52E5] ← X
$5265  AE E3 52  LDX $52E3        ; X ← [shrp_save_x $52E3]
$5268  AC E4 52  LDY $52E4        ; Y ← [shrp_save_y $52E4]
$526B  60        RTS              ; 返回

shrp_frag_type:
$526C  01 01 01 01 02 02 02 02  .byte $01,$01,$01,$01,$02,$02,$02,$02 ; 碎片类型表
$5274  01 01 01 01 02 02 02 02  .byte $01,$01,$01,$01,$02,$02,$02,$02
$527C  01 01 01 01 01 01 01 01  .byte $01,$01,$01,$01,$01,$01,$01,$01
$5284  01 01 01 01 01 01 01 01  .byte $01,$01,$01,$01,$01,$01,$01,$01
$528C  01 01 01 02 02 02 03 03  .byte $01,$01,$01,$02,$02,$02,$03,$03
$5294  03 04 04 04 05 05 06 06  .byte $03,$04,$04,$04,$05,$05,$06,$06
$529C  01 01 01 01 02 02 02 02  .byte $01,$01,$01,$01,$02,$02,$02,$02
$52A4  01 01 01 01 02 02 02 02  .byte $01,$01,$01,$01,$02,$02,$02,$02
$52AC  01 02 03 04 05 06 01 02  .byte $01,$02,$03,$04,$05,$06,$01,$02
$52B4  03 04 05 06 01 02 03 04  .byte $03,$04,$05,$06,$01,$02,$03,$04

shrp_ypos_mask:
$52BC  07 03 07 03 07           .byte $07,$03,$07,$03,$07 ; 碎片 Y 位置掩码

shrp_ypos_half:
$52C1  04 02 04 02 04           .byte $04,$02,$04,$02,$04 ; 碎片 Y 半格偏移

shrp_xpos_mask:
$52C6  07 07 0F 03 07           .byte $07,$07,$0F,$03,$07 ; 碎片 X 位置掩码

shrp_xpos_half:
$52CB  04 04 08 02 04           .byte $04,$04,$08,$02,$04 ; 碎片 X 半格偏移

shrp_count_tab:
$52D0  06 03 0B 0E 0E           .byte $06,$03,$0B,$0E,$0E ; 碎片数量表

shrp_vel_mask:
$52D5  00 0F 0F 07 07 07 07     .byte $00,$0F,$0F,$07,$07,$07,$07 ; 碎片速度掩码

shrp_color_sets:
$52DC  07 03 08 04              .byte $07,$03,$08,$04 ; 碎片颜色组

shrp_pos75:
$52E0  00                       .byte $00 ; shrp_pos75

shrp_color_tmp:
$52E1  00                       .byte $00 ; shrp_color_tmp

shrp_type:
$52E2  00                       .byte $00 ; shrp_type

shrp_save_x:
$52E3  00                       .byte $00 ; shrp_save_x

shrp_save_y:
$52E4  00                       .byte $00 ; shrp_save_y

shrp_prev_slot:
$52E5  00 00                    .byte $00,$00 ; shrp_prev_slot

shrp_type_x16:
$52E7  00                       .byte $00 ; shrp_type_x16

shrp_col_lo:
$52E8  00                       .byte $00 ; shrp_col_lo

shrp_col_hi:
$52E9  00                       .byte $00 ; shrp_col_hi

shrp_row:
$52EA  00 00 00 00              .byte $00,$00,$00,$00 ; shrp_row

; ── $52EE  update_shrapnel  [shrapnel] ──
; Move/erase shrapnel, test ground and entity collisions.

update_shrapnel:
$52EE  A2 00     LDX #$00         ; X ← #$00
$52F0  86 85     STX $85          ; [$0085] ← X
UpdateShrapnel_Loop_52F2:
$52F2  BD B2 58  LDA $58B2,X      ; A ← [shrp_old_xlo_x8 $58B2+X]
$52F5  4A        LSR A            ; A ← 逻辑右移一位
$52F6  4A        LSR A            ; A ← 逻辑右移一位
$52F7  4A        LSR A            ; A ← 逻辑右移一位
$52F8  85 83     STA $83          ; [$0083] ← A
$52FA  BD DC 58  LDA $58DC,X      ; A ← [shrp_old_status $58DC+X]
$52FD  85 86     STA $86          ; [$0086] ← A
$52FF  20 02 54  JSR $5402        ; 调用 L_5402
$5302  A6 85     LDX $85          ; X ← [$0085]
$5304  BC C0 58  LDY $58C0,X      ; Y ← [shrp_old_xhi $58C0+X]
$5307  BD EA 58  LDA $58EA,X      ; A ← [shrp_old_color $58EA+X]
$530A  85 8F     STA $8F          ; [$008F] ← A
$530C  BD CE 58  LDA $58CE,X      ; A ← [shrp_old_y $58CE+X]
$530F  AA        TAX              ; X ← A
$5310  20 20 54  JSR $5420        ; 调用 draw_shrap_frag
$5313  E6 85     INC $85          ; [$0085] ← [$0085]+1
$5315  A6 85     LDX $85          ; X ← [$0085]
$5317  E0 0E     CPX #$0E         ; 比较 X 与 #$0E
$5319  90 D7     BCC $52F2        ; 若 C=0 则跳转 UpdateShrapnel_Loop_52F2
$531B  A2 00     LDX #$00         ; X ← #$00
UpdateShrapnel_Loop_531D:
$531D  86 85     STX $85          ; [$0085] ← X
$531F  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$5322  69 CB     ADC #$CB         ; A ← A + #$CB + C
$5324  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$5327  AD E5 42  LDA $42E5        ; A ← [$42E5]
$532A  69 39     ADC #$39         ; A ← A + #$39 + C
$532C  8D E5 42  STA $42E5        ; [$42E5] ← A
$532F  A6 85     LDX $85          ; X ← [$0085]
$5331  BD 50 58  LDA $5850,X      ; A ← [shrp_xlo_x8 $5850+X]
$5334  4A        LSR A            ; A ← 逻辑右移一位
$5335  4A        LSR A            ; A ← 逻辑右移一位
$5336  4A        LSR A            ; A ← 逻辑右移一位
$5337  85 83     STA $83          ; [$0083] ← A
$5339  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$533C  85 86     STA $86          ; [$0086] ← A
$533E  20 02 54  JSR $5402        ; 调用 L_5402
$5341  A6 85     LDX $85          ; X ← [$0085]
$5343  BC 5E 58  LDY $585E,X      ; Y ← [shrp_xhi $585E+X]
$5346  BD 7A 58  LDA $587A,X      ; A ← [shrp_y $587A+X]
$5349  AA        TAX              ; X ← A
$534A  20 60 54  JSR $5460        ; 调用 L_5460
$534D  B0 13     BCS $5362        ; 若 C=1 则跳转 UpdateShrapnel_NoColl
$534F  A6 85     LDX $85          ; X ← [$0085]
$5351  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$5354  C9 03     CMP #$03         ; 比较 A 与 #$03
$5356  90 0A     BCC $5362        ; 若 C=0 则跳转 UpdateShrapnel_NoColl
$5358  20 91 54  JSR $5491        ; 调用 test_shrp_hit_para
$535B  90 05     BCC $5362        ; 若 C=0 则跳转 UpdateShrapnel_NoColl
$535D  20 52 55  JSR $5552        ; 调用 test_shrp_hit_flier
$5360  90 00     BCC $5362        ; 若 C=0 则跳转 UpdateShrapnel_NoColl
UpdateShrapnel_NoColl:
$5362  A6 85     LDX $85          ; X ← [$0085]
$5364  BC 5E 58  LDY $585E,X      ; Y ← [shrp_xhi $585E+X]
$5367  BD A4 58  LDA $58A4,X      ; A ← [shrp_color $58A4+X]
$536A  85 8F     STA $8F          ; [$008F] ← A
$536C  BD 7A 58  LDA $587A,X      ; A ← [shrp_y $587A+X]
$536F  AA        TAX              ; X ← A
$5370  20 20 54  JSR $5420        ; 调用 draw_shrap_frag
$5373  A6 85     LDX $85          ; X ← [$0085]
$5375  BD A4 58  LDA $58A4,X      ; A ← [shrp_color $58A4+X]
$5378  9D EA 58  STA $58EA,X      ; [shrp_old_color $58EA+X] ← A
$537B  BD 50 58  LDA $5850,X      ; A ← [shrp_xlo_x8 $5850+X]
$537E  9D B2 58  STA $58B2,X      ; [shrp_old_xlo_x8 $58B2+X] ← A
$5381  BD 5E 58  LDA $585E,X      ; A ← [shrp_xhi $585E+X]
$5384  9D C0 58  STA $58C0,X      ; [shrp_old_xhi $58C0+X] ← A
$5387  BD 7A 58  LDA $587A,X      ; A ← [shrp_y $587A+X]
$538A  9D CE 58  STA $58CE,X      ; [shrp_old_y $58CE+X] ← A
$538D  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$5390  9D DC 58  STA $58DC,X      ; [shrp_old_status $58DC+X] ← A
$5393  F0 64     BEQ $53F9        ; 若 Z=1 则跳转 UpdateShrapnel_Next
$5395  BD 50 58  LDA $5850,X      ; A ← [shrp_xlo_x8 $5850+X]
$5398  18        CLC              ; 清进位 C
$5399  7D 6C 58  ADC $586C,X      ; A ← A + [shrp_xvel $586C+X] + C
$539C  10 09     BPL $53A7        ; 若 N=0 则跳转 UpdateShrapnel_NotNeg
$539E  18        CLC              ; 清进位 C
$539F  69 38     ADC #$38         ; A ← A + #$38 + C
$53A1  DE 5E 58  DEC $585E,X      ; [shrp_xhi $585E+X] ← [shrp_xhi $585E+X]-1
$53A4  4C B0 53  JMP $53B0        ; 跳转 UpdateShrapnel_Comm
UpdateShrapnel_NotNeg:
$53A7  C9 38     CMP #$38         ; 比较 A 与 #$38
$53A9  90 05     BCC $53B0        ; 若 C=0 则跳转 UpdateShrapnel_Comm
$53AB  E9 38     SBC #$38         ; A ← A - #$38 - (1-C)
$53AD  FE 5E 58  INC $585E,X      ; [shrp_xhi $585E+X] ← [shrp_xhi $585E+X]+1
UpdateShrapnel_Comm:
$53B0  9D 50 58  STA $5850,X      ; [shrp_xlo_x8 $5850+X] ← A
$53B3  BD 5E 58  LDA $585E,X      ; A ← [shrp_xhi $585E+X]
$53B6  30 3C     BMI $53F4        ; 若 N=1 则跳转 UpdateShrapnel_Disable
$53B8  F0 3A     BEQ $53F4        ; 若 Z=1 则跳转 UpdateShrapnel_Disable
$53BA  C9 26     CMP #$26         ; 比较 A 与 #$26
$53BC  B0 36     BCS $53F4        ; 若 C=1 则跳转 UpdateShrapnel_Disable
$53BE  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$53C1  29 1F     AND #$1F         ; A ← A & #$1F
$53C3  F0 2F     BEQ $53F4        ; 若 Z=1 则跳转 UpdateShrapnel_Disable
$53C5  38        SEC              ; 置进位 C
$53C6  FE 88 58  INC $5888,X      ; [shrp_yvel $5888+X] ← [shrp_yvel $5888+X]+1
$53C9  FE 88 58  INC $5888,X      ; [shrp_yvel $5888+X] ← [shrp_yvel $5888+X]+1
$53CC  30 01     BMI $53CF        ; 若 N=1 则跳转 UpdateShrapnel_NegY
$53CE  18        CLC              ; 清进位 C
UpdateShrapnel_NegY:
$53CF  08        PHP              ; 压栈 P
$53D0  BD 88 58  LDA $5888,X      ; A ← [shrp_yvel $5888+X]
$53D3  6A        ROR A            ; A ← 循环右移一位
$53D4  28        PLP              ; 出栈 → P
$53D5  08        PHP              ; 压栈 P
$53D6  6A        ROR A            ; A ← 循环右移一位
$53D7  28        PLP              ; 出栈 → P
$53D8  6A        ROR A            ; A ← 循环右移一位
$53D9  18        CLC              ; 清进位 C
$53DA  7D 7A 58  ADC $587A,X      ; A ← A + [shrp_y $587A+X] + C
$53DD  9D 7A 58  STA $587A,X      ; [shrp_y $587A+X] ← A
$53E0  C9 BE     CMP #$BE         ; 比较 A 与 #$BE
$53E2  B0 10     BCS $53F4        ; 若 C=1 则跳转 UpdateShrapnel_Disable
$53E4  AC E8 42  LDY $42E8        ; Y ← [gun_destroy_timer $42E8]
$53E7  D0 10     BNE $53F9        ; 若 Z=0 则跳转 UpdateShrapnel_Next
$53E9  BC 96 58  LDY $5896,X      ; Y ← [shrp_status $5896+X]
$53EC  C0 03     CPY #$03         ; 比较 Y 与 #$03
$53EE  90 09     BCC $53F9        ; 若 C=0 则跳转 UpdateShrapnel_Next
$53F0  C9 96     CMP #$96         ; 比较 A 与 #$96
$53F2  90 05     BCC $53F9        ; 若 C=0 则跳转 UpdateShrapnel_Next
UpdateShrapnel_Disable:
$53F4  A9 00     LDA #$00         ; A ← #$00
$53F6  9D 96 58  STA $5896,X      ; [shrp_status $5896+X] ← A
UpdateShrapnel_Next:
$53F9  E8        INX              ; X ← X+1
$53FA  E0 0E     CPX #$0E         ; 比较 X 与 #$0E
$53FC  B0 03     BCS $5401        ; 若 C=1 则跳转 UpdateShrapnel_Return
$53FE  4C 1D 53  JMP $531D        ; 跳转 UpdateShrapnel_Loop_531D
UpdateShrapnel_Return:
$5401  60        RTS              ; 返回
L_5402:
$5402  A5 86     LDA $86          ; A ← [$0086]
$5404  0A        ASL A            ; A ← 左移一位
$5405  AA        TAX              ; X ← A
$5406  BD 58 56  LDA $5658,X      ; A ← [shrapnel_addrs $5658+X]
$5409  85 80     STA $80          ; [$0080] ← A
$540B  BD 59 56  LDA $5659,X      ; A ← [$5659+X]
$540E  85 81     STA $81          ; [$0081] ← A
$5410  A6 83     LDX $83          ; X ← [$0083]
$5412  BC 51 56  LDY $5651,X      ; Y ← [$5651+X]
$5415  A2 09     LDX #$09         ; X ← #$09
UpdateShrapnel_Loop_5417:
$5417  B1 80     LDA ($80),Y      ; A ← [($80)+Y]
$5419  95 76     STA $76,X        ; [$0076+X] ← A
$541B  88        DEY              ; Y ← Y-1
$541C  CA        DEX              ; X ← X-1
$541D  10 F8     BPL $5417        ; 若 N=0 则跳转 UpdateShrapnel_Loop_5417
$541F  60        RTS              ; 返回

; ── $5420  draw_shrap_frag  [shrapnel] ──
; XOR draw one shrapnel fragment and handle collision bits (hand-written JS).

draw_shrap_frag:
$5420  86 84     STX $84          ; [$0084] ← X
$5422  98        TYA              ; A ← Y
$5423  29 01     AND #$01         ; A ← A & #$01
$5425  18        CLC              ; 清进位 C
$5426  65 8F     ADC $8F          ; A ← A + [$008F] + C
$5428  AA        TAX              ; X ← A
$5429  BD 46 56  LDA $5646,X      ; A ← [colors_even $5646+X]
$542C  85 8D     STA $8D          ; [$008D] ← A
$542E  BD 47 56  LDA $5647,X      ; A ← [colors_odd $5647+X]
$5431  85 8E     STA $8E          ; [$008E] ← A
$5433  A2 00     LDX #$00         ; X ← #$00
DrawShrapFrag_Loop_5435:
$5435  86 82     STX $82          ; [$0082] ← X
$5437  A6 84     LDX $84          ; X ← [$0084]
$5439  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$543C  85 81     STA $81          ; [$0081] ← A
$543E  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5441  85 80     STA $80          ; [$0080] ← A
$5443  E6 84     INC $84          ; [$0084] ← [$0084]+1
$5445  A6 82     LDX $82          ; X ← [$0082]
$5447  B5 76     LDA $76,X        ; A ← [$0076+X]
$5449  25 8D     AND $8D          ; A ← A & [$008D]
$544B  51 80     EOR ($80),Y      ; A ← A ^ [($80)+Y]
$544D  91 80     STA ($80),Y      ; [($80)+Y] ← A
$544F  C8        INY              ; Y ← Y+1
$5450  E8        INX              ; X ← X+1
$5451  B5 76     LDA $76,X        ; A ← [$0076+X]
$5453  25 8E     AND $8E          ; A ← A & [$008E]
$5455  51 80     EOR ($80),Y      ; A ← A ^ [($80)+Y]
$5457  91 80     STA ($80),Y      ; [($80)+Y] ← A
$5459  88        DEY              ; Y ← Y-1
$545A  E8        INX              ; X ← X+1
$545B  E0 0A     CPX #$0A         ; 比较 X 与 #$0A
$545D  90 D6     BCC $5435        ; 若 C=0 则跳转 DrawShrapFrag_Loop_5435
$545F  60        RTS              ; 返回
L_5460:
$5460  86 84     STX $84          ; [$0084] ← X
$5462  A2 00     LDX #$00         ; X ← #$00
DrawShrapFrag_Loop_5464:
$5464  86 82     STX $82          ; [$0082] ← X
$5466  A6 84     LDX $84          ; X ← [$0084]
$5468  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$546B  85 81     STA $81          ; [$0081] ← A
$546D  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5470  85 80     STA $80          ; [$0080] ← A
$5472  E6 84     INC $84          ; [$0084] ← [$0084]+1
$5474  A6 82     LDX $82          ; X ← [$0082]
$5476  B5 76     LDA $76,X        ; A ← [$0076+X]
$5478  29 7F     AND #$7F         ; A ← A & #$7F
$547A  31 80     AND ($80),Y      ; A ← A & [($80)+Y]
$547C  D0 11     BNE $548F        ; 若 Z=0 则跳转 DrawShrapFrag_Collided
$547E  C8        INY              ; Y ← Y+1
$547F  E8        INX              ; X ← X+1
$5480  B5 76     LDA $76,X        ; A ← [$0076+X]
$5482  29 7F     AND #$7F         ; A ← A & #$7F
$5484  31 80     AND ($80),Y      ; A ← A & [($80)+Y]
$5486  D0 07     BNE $548F        ; 若 Z=0 则跳转 DrawShrapFrag_Collided
$5488  88        DEY              ; Y ← Y-1
$5489  E8        INX              ; X ← X+1
$548A  E0 0A     CPX #$0A         ; 比较 X 与 #$0A
$548C  90 D6     BCC $5464        ; 若 C=0 则跳转 DrawShrapFrag_Loop_5464
$548E  60        RTS              ; 返回
DrawShrapFrag_Collided:
$548F  18        CLC              ; 清进位 C
$5490  60        RTS              ; 返回

; ── $5491  test_shrp_hit_para  [shrapnel] ──
; Test shrapnel against parachute/body masks (hand-written JS).

test_shrp_hit_para:
$5491  A6 85     LDX $85          ; X ← [$0085]
$5493  BD 7A 58  LDA $587A,X      ; A ← [shrp_y $587A+X]
$5496  85 84     STA $84          ; [$0084] ← A
$5498  BD 5E 58  LDA $585E,X      ; A ← [shrp_xhi $585E+X]
$549B  85 87     STA $87          ; [$0087] ← A
$549D  A2 00     LDX #$00         ; X ← #$00
TestShrpHitPara_Loop_549F:
$549F  86 88     STX $88          ; [$0088] ← X
$54A1  BC 6D 43  LDY $436D,X      ; Y ← [para_status $436D+X]
$54A4  F0 53     BEQ $54F9        ; 若 Z=1 则跳转 TestShrpHitPara_Next
$54A6  BC 6E 43  LDY $436E,X      ; Y ← [para_old_status $436E+X]
$54A9  F0 4E     BEQ $54F9        ; 若 Z=1 则跳转 TestShrpHitPara_Next
$54AB  38        SEC              ; 置进位 C
$54AC  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$54AF  E5 87     SBC $87          ; A ← A - [$0087] - (1-C)
$54B1  C9 02     CMP #$02         ; 比较 A 与 #$02
$54B3  B0 44     BCS $54F9        ; 若 C=1 则跳转 TestShrpHitPara_Next
$54B5  85 87     STA $87          ; [$0087] ← A
$54B7  A5 84     LDA $84          ; A ← [$0084]
$54B9  38        SEC              ; 置进位 C
$54BA  FD 71 43  SBC $4371,X      ; A ← A - [para_old_ypos $4371+X] - (1-C)
$54BD  C0 00     CPY #$00         ; 比较 Y 与 #$00
$54BF  10 06     BPL $54C7        ; 若 N=0 则跳转 TestShrpHitPara_HasChute
$54C1  C9 0A     CMP #$0A         ; 比较 A 与 #$0A
$54C3  90 0A     BCC $54CF        ; 若 C=0 则跳转 TestShrpHitPara_Overlap_54CF
$54C5  B0 32     BCS $54F9        ; 若 C=1 则跳转 TestShrpHitPara_Next
TestShrpHitPara_HasChute:
$54C7  C9 FC     CMP #$FC         ; 比较 A 与 #$FC
$54C9  B0 04     BCS $54CF        ; 若 C=1 则跳转 TestShrpHitPara_Overlap_54CF
$54CB  C9 0A     CMP #$0A         ; 比较 A 与 #$0A
$54CD  B0 2A     BCS $54F9        ; 若 C=1 则跳转 TestShrpHitPara_Next
TestShrpHitPara_Overlap_54CF:
$54CF  C9 00     CMP #$00         ; 比较 A 与 #$00
$54D1  30 06     BMI $54D9        ; 若 N=1 则跳转 TestShrpHitPara_ParaBelow
$54D3  A8        TAY              ; Y ← A
$54D4  A2 00     LDX #$00         ; X ← #$00
$54D6  4C E1 54  JMP $54E1        ; 跳转 TestShrpHitPara_Comm_54E1
TestShrpHitPara_ParaBelow:
$54D9  49 FF     EOR #$FF         ; A ← A ^ #$FF
$54DB  18        CLC              ; 清进位 C
$54DC  69 01     ADC #$01         ; A ← A + #$01 + C
$54DE  AA        TAX              ; X ← A
$54DF  A0 00     LDY #$00         ; Y ← #$00
TestShrpHitPara_Comm_54E1:
$54E1  8A        TXA              ; A ← X
$54E2  0A        ASL A            ; A ← 左移一位
$54E3  18        CLC              ; 清进位 C
$54E4  65 87     ADC $87          ; A ← A + [$0087] + C
$54E6  AA        TAX              ; X ← A
TestShrpHitPara_Loop_54E7:
$54E7  B5 76     LDA $76,X        ; A ← [$0076+X]
$54E9  39 AE 60  AND $60AE,Y      ; A ← A & [para_img $60AE+Y]
$54EC  D0 16     BNE $5504        ; 若 Z=0 则跳转 TestShrpHitPara_Clash_5504
$54EE  C8        INY              ; Y ← Y+1
$54EF  C0 0A     CPY #$0A         ; 比较 Y 与 #$0A
$54F1  B0 06     BCS $54F9        ; 若 C=1 则跳转 TestShrpHitPara_Next
$54F3  E8        INX              ; X ← X+1
$54F4  E8        INX              ; X ← X+1
$54F5  E0 0A     CPX #$0A         ; 比较 X 与 #$0A
$54F7  90 EE     BCC $54E7        ; 若 C=0 则跳转 TestShrpHitPara_Loop_54E7
TestShrpHitPara_Next:
$54F9  A5 88     LDA $88          ; A ← [$0088]
$54FB  18        CLC              ; 清进位 C
$54FC  69 05     ADC #$05         ; A ← A + #$05 + C
$54FE  AA        TAX              ; X ← A
$54FF  E0 28     CPX #$28         ; 比较 X 与 #$28
$5501  90 9C     BCC $549F        ; 若 C=0 则跳转 TestShrpHitPara_Loop_549F
$5503  60        RTS              ; 返回
TestShrpHitPara_Clash_5504:
$5504  A6 88     LDX $88          ; X ← [$0088]
$5506  C0 04     CPY #$04         ; 比较 Y 与 #$04
$5508  B0 0A     BCS $5514        ; 若 C=1 则跳转 TestShrpHitPara_BodyShot
$550A  A9 FF     LDA #$FF         ; A ← #$FF
$550C  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
$550F  A9 01     LDA #$01         ; A ← #$01
$5511  4C 27 55  JMP $5527        ; 跳转 TestShrpHitPara_Explode
TestShrpHitPara_BodyShot:
$5514  BD 6D 43  LDA $436D,X      ; A ← [para_status $436D+X]
$5517  F0 05     BEQ $551E        ; 若 Z=1 则跳转 TestShrpHitPara_SkipZ
$5519  A9 00     LDA #$00         ; A ← #$00
$551B  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
TestShrpHitPara_SkipZ:
$551E  A9 02     LDA #$02         ; A ← #$02
$5520  A2 00     LDX #$00         ; X ← #$00
$5522  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$5525  A9 00     LDA #$00         ; A ← #$00
TestShrpHitPara_Explode:
$5527  A6 88     LDX $88          ; X ← [$0088]
$5529  48        PHA              ; 压栈 A
$552A  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$552D  48        PHA              ; 压栈 A
$552E  A9 00     LDA #$00         ; A ← #$00
$5530  48        PHA              ; 压栈 A
$5531  BD 71 43  LDA $4371,X      ; A ← [para_old_ypos $4371+X]
$5534  48        PHA              ; 压栈 A
$5535  A9 00     LDA #$00         ; A ← #$00
$5537  48        PHA              ; 压栈 A
$5538  A9 01     LDA #$01         ; A ← #$01
$553A  48        PHA              ; 压栈 A
$553B  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$553E  A6 85     LDX $85          ; X ← [$0085]
$5540  BD 50 58  LDA $5850,X      ; A ← [shrp_xlo_x8 $5850+X]
$5543  4A        LSR A            ; A ← 逻辑右移一位
$5544  4A        LSR A            ; A ← 逻辑右移一位
$5545  4A        LSR A            ; A ← 逻辑右移一位
$5546  85 83     STA $83          ; [$0083] ← A
$5548  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$554B  85 86     STA $86          ; [$0086] ← A
$554D  20 02 54  JSR $5402        ; 调用 L_5402
$5550  18        CLC              ; 清进位 C
$5551  60        RTS              ; 返回

; ── $5552  test_shrp_hit_flier  [shrapnel] ──
; Test shrapnel against helicopter/bomber sprite masks (hand-written JS).

test_shrp_hit_flier:
$5552  A6 85     LDX $85          ; X ← [$0085]
$5554  BD 7A 58  LDA $587A,X      ; A ← [shrp_y $587A+X]
$5557  85 84     STA $84          ; [$0084] ← A
$5559  BD 5E 58  LDA $585E,X      ; A ← [shrp_xhi $585E+X]
$555C  85 87     STA $87          ; [$0087] ← A
$555E  A2 00     LDX #$00         ; X ← #$00
TestShrpHitPara_FlierLoop:
$5560  86 88     STX $88          ; [$0088] ← X
$5562  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$5565  F0 05     BEQ $556C        ; 若 Z=1 则跳转 TestShrpHitPara_NotActive
$5567  BD 49 43  LDA $4349,X      ; A ← [flier_status $4349+X]
$556A  D0 03     BNE $556F        ; 若 Z=0 则跳转 TestShrpHitPara_Active
TestShrpHitPara_NotActive:
$556C  4C FD 55  JMP $55FD        ; 跳转 TestShrpHitPara_NextFlier
TestShrpHitPara_Active:
$556F  38        SEC              ; 置进位 C
$5570  A5 87     LDA $87          ; A ← [$0087]
$5572  FD 47 43  SBC $4347,X      ; A ← A - [flier_old_x_hi $4347+X] - (1-C)
$5575  C9 04     CMP #$04         ; 比较 A 与 #$04
$5577  90 07     BCC $5580        ; 若 C=0 则跳转 TestShrpHitPara_XOverlap
$5579  C9 FF     CMP #$FF         ; 比较 A 与 #$FF
$557B  F0 03     BEQ $5580        ; 若 Z=1 则跳转 TestShrpHitPara_XOverlap
$557D  4C FD 55  JMP $55FD        ; 跳转 TestShrpHitPara_NextFlier
TestShrpHitPara_XOverlap:
$5580  85 8B     STA $8B          ; [$008B] ← A
$5582  A5 84     LDA $84          ; A ← [$0084]
$5584  38        SEC              ; 置进位 C
$5585  FD 46 43  SBC $4346,X      ; A ← A - [flier_old_y $4346+X] - (1-C)
$5588  C9 0A     CMP #$0A         ; 比较 A 与 #$0A
$558A  90 04     BCC $5590        ; 若 C=0 则跳转 TestShrpHitPara_Overlap_5590
$558C  C9 FC     CMP #$FC         ; 比较 A 与 #$FC
$558E  90 6D     BCC $55FD        ; 若 C=0 则跳转 TestShrpHitPara_NextFlier
TestShrpHitPara_Overlap_5590:
$5590  C9 00     CMP #$00         ; 比较 A 与 #$00
$5592  30 06     BMI $559A        ; 若 N=1 则跳转 TestShrpHitPara_FlierBelow
$5594  A8        TAY              ; Y ← A
$5595  A2 00     LDX #$00         ; X ← #$00
$5597  4C A2 55  JMP $55A2        ; 跳转 TestShrpHitPara_Comm_55A2
TestShrpHitPara_FlierBelow:
$559A  49 FF     EOR #$FF         ; A ← A ^ #$FF
$559C  18        CLC              ; 清进位 C
$559D  69 01     ADC #$01         ; A ← A + #$01 + C
$559F  AA        TAX              ; X ← A
$55A0  A0 00     LDY #$00         ; Y ← #$00
TestShrpHitPara_Comm_55A2:
$55A2  8A        TXA              ; A ← X
$55A3  0A        ASL A            ; A ← 左移一位
$55A4  85 8C     STA $8C          ; [$008C] ← A
$55A6  98        TYA              ; A ← Y
$55A7  0A        ASL A            ; A ← 左移一位
$55A8  85 82     STA $82          ; [$0082] ← A
$55AA  0A        ASL A            ; A ← 左移一位
$55AB  0A        ASL A            ; A ← 左移一位
$55AC  65 82     ADC $82          ; A ← A + [$0082] + C
$55AE  65 8B     ADC $8B          ; A ← A + [$008B] + C
$55B0  85 8B     STA $8B          ; [$008B] ← A
$55B2  A6 88     LDX $88          ; X ← [$0088]
$55B4  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$55B7  A8        TAY              ; Y ← A
$55B8  B9 1F 64  LDA $641F,Y      ; A ← [flier_addrs $641F+Y]
$55BB  85 89     STA $89          ; [$0089] ← A
$55BD  B9 20 64  LDA $6420,Y      ; A ← [$6420+Y]
$55C0  85 8A     STA $8A          ; [$008A] ← A
$55C2  BC 48 43  LDY $4348,X      ; Y ← [flier_old_x_lo $4348+X]
$55C5  B9 18 64  LDA $6418,Y      ; A ← [flier_bmp_off $6418+Y]
$55C8  18        CLC              ; 清进位 C
$55C9  65 89     ADC $89          ; A ← A + [$0089] + C
$55CB  85 89     STA $89          ; [$0089] ← A
$55CD  90 02     BCC $55D1        ; 若 C=0 则跳转 TestShrpHitPara_NoInc
$55CF  E6 8A     INC $8A          ; [$008A] ← [$008A]+1
TestShrpHitPara_NoInc:
$55D1  A6 8C     LDX $8C          ; X ← [$008C]
$55D3  A4 8B     LDY $8B          ; Y ← [$008B]
TestShrpHitPara_Loop_55D5:
$55D5  A5 8B     LDA $8B          ; A ← [$008B]
$55D7  30 08     BMI $55E1        ; 若 N=1 则跳转 TestShrpHitPara_SkipNeg
$55D9  B5 76     LDA $76,X        ; A ← [$0076+X]
$55DB  29 7F     AND #$7F         ; A ← A & #$7F
$55DD  31 89     AND ($89),Y      ; A ← A & [($89)+Y]
$55DF  D0 2A     BNE $560B        ; 若 Z=0 则跳转 TestShrpHitPara_Clash_560B
TestShrpHitPara_SkipNeg:
$55E1  C8        INY              ; Y ← Y+1
$55E2  E8        INX              ; X ← X+1
$55E3  A5 8B     LDA $8B          ; A ← [$008B]
$55E5  C9 03     CMP #$03         ; 比较 A 与 #$03
$55E7  F0 08     BEQ $55F1        ; 若 Z=1 则跳转 TestShrpHitPara_NoChk2
$55E9  B5 76     LDA $76,X        ; A ← [$0076+X]
$55EB  29 7F     AND #$7F         ; A ← A & #$7F
$55ED  31 89     AND ($89),Y      ; A ← A & [($89)+Y]
$55EF  D0 1A     BNE $560B        ; 若 Z=0 则跳转 TestShrpHitPara_Clash_560B
TestShrpHitPara_NoChk2:
$55F1  C8        INY              ; Y ← Y+1
$55F2  C8        INY              ; Y ← Y+1
$55F3  C8        INY              ; Y ← Y+1
$55F4  E8        INX              ; X ← X+1
$55F5  C0 28     CPY #$28         ; 比较 Y 与 #$28
$55F7  B0 04     BCS $55FD        ; 若 C=1 则跳转 TestShrpHitPara_NextFlier
$55F9  E0 0A     CPX #$0A         ; 比较 X 与 #$0A
$55FB  90 D8     BCC $55D5        ; 若 C=0 则跳转 TestShrpHitPara_Loop_55D5
TestShrpHitPara_NextFlier:
$55FD  A5 88     LDA $88          ; A ← [$0088]
$55FF  18        CLC              ; 清进位 C
$5600  69 0A     ADC #$0A         ; A ← A + #$0A + C
$5602  AA        TAX              ; X ← A
$5603  E0 28     CPX #$28         ; 比较 X 与 #$28
$5605  B0 03     BCS $560A        ; 若 C=1 则跳转 TestShrpHitPara_Return
$5607  4C 60 55  JMP $5560        ; 跳转 TestShrpHitPara_FlierLoop
TestShrpHitPara_Return:
$560A  60        RTS              ; 返回
TestShrpHitPara_Clash_560B:
$560B  A6 88     LDX $88          ; X ← [$0088]
$560D  A9 00     LDA #$00         ; A ← #$00
$560F  9D 49 43  STA $4349,X      ; [flier_status $4349+X] ← A
$5612  A9 02     LDA #$02         ; A ← #$02
$5614  48        PHA              ; 压栈 A
$5615  BD 47 43  LDA $4347,X      ; A ← [flier_old_x_hi $4347+X]
$5618  48        PHA              ; 压栈 A
$5619  BD 48 43  LDA $4348,X      ; A ← [flier_old_x_lo $4348+X]
$561C  48        PHA              ; 压栈 A
$561D  BD 46 43  LDA $4346,X      ; A ← [flier_old_y $4346+X]
$5620  48        PHA              ; 压栈 A
$5621  BD 4D 43  LDA $434D,X      ; A ← [flier_x_vel $434D+X]
$5624  48        PHA              ; 压栈 A
$5625  A9 00     LDA #$00         ; A ← #$00
$5627  48        PHA              ; 压栈 A
$5628  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$562B  A9 05     LDA #$05         ; A ← #$05
$562D  A2 00     LDX #$00         ; X ← #$00
$562F  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$5632  A6 85     LDX $85          ; X ← [$0085]
$5634  BD 50 58  LDA $5850,X      ; A ← [shrp_xlo_x8 $5850+X]
$5637  4A        LSR A            ; A ← 逻辑右移一位
$5638  4A        LSR A            ; A ← 逻辑右移一位
$5639  4A        LSR A            ; A ← 逻辑右移一位
$563A  85 83     STA $83          ; [$0083] ← A
$563C  BD 96 58  LDA $5896,X      ; A ← [shrp_status $5896+X]
$563F  85 86     STA $86          ; [$0086] ← A
$5641  20 02 54  JSR $5402        ; 调用 L_5402
$5644  18        CLC              ; 清进位 C
$5645  60        RTS              ; 返回

colors_even:
$5646  FF                       .byte $FF ; 偶列颜色表

colors_odd:
$5647  FF FF                    .byte $FF,$FF ; 奇列颜色表

ground_color_e:
$5649  2A                       .byte $2A ; 地面颜色（偶列）

ground_color_o:
$564A  55 2A 55 AA D5 AA D5 09  .byte $55,$2A,$55,$AA,$D5,$AA,$D5,$09 ; 地面颜色（奇列）  "U*U*U*U"
$5652  13 1D 27 31 3B 45        .byte $13,$1D,$27,$31,$3B,$45 ; "'1;E"

shrapnel_addrs:
$5658  66 56 AC 56 F2 56 38 57  .byte $66,$56,$AC,$56,$F2,$56,$38,$57 ; 碎片位图地址表  "fV,VrV8W"
$5660  7E 57 C4 57 0A 58        .byte $7E,$57,$C4,$57,$0A,$58 ; "~WDW"

shrapnel_blank:
$5666  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片擦除位图
$566E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$5676  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$567E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$5686  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$568E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$5696  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$569E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00
$56A6  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrapnel_1:
$56AC  80 80 80 80 88 80 80 80  .byte $80,$80,$80,$80,$88,$80,$80,$80 ; 碎片位图 1
$56B4  80 80 80 80 80 80 90 80  .byte $80,$80,$80,$80,$80,$80,$90,$80
$56BC  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$56C4  A0 80 80 80 80 80 80 80  .byte $A0,$80,$80,$80,$80,$80,$80,$80
$56CC  80 80 C0 80 80 80 80 80  .byte $80,$80,$C0,$80,$80,$80,$80,$80
$56D4  80 80 80 80 80 81 80 80  .byte $80,$80,$80,$80,$80,$81,$80,$80
$56DC  80 80 80 80 80 80 80 82  .byte $80,$80,$80,$80,$80,$80,$80,$82
$56E4  80 80 80 80 80 80 80 80  .byte $80,$80,$80,$80,$80,$80,$80,$80
$56EC  80 84 80 80 80 80        .byte $80,$84,$80,$80,$80,$80

shrapnel_2:
$56F2  80 80 88 80 8C 80 80 80  .byte $80,$80,$88,$80,$8C,$80,$80,$80 ; 碎片位图 2
$56FA  80 80 80 80 80 80 B0 80  .byte $80,$80,$80,$80,$80,$80,$B0,$80
$5702  90 80 80 80 80 80 80 80  .byte $90,$80,$80,$80,$80,$80,$80,$80
$570A  F0 80 80 80 80 80 80 80  .byte $F0,$80,$80,$80,$80,$80,$80,$80
$5712  80 80 E0 80 C0 80 80 80  .byte $80,$80,$E0,$80,$C0,$80,$80,$80
$571A  80 80 80 81 80 81 80 81  .byte $80,$80,$80,$81,$80,$81,$80,$81
$5722  80 80 80 80 80 80 80 83  .byte $80,$80,$80,$80,$80,$80,$80,$83
$572A  80 82 80 80 80 80 80 84  .byte $80,$82,$80,$80,$80,$80,$80,$84
$5732  80 8C 80 80 80 80        .byte $80,$8C,$80,$80,$80,$80

shrapnel_3:
$5738  80 80 88 80 BC 80 98 80  .byte $80,$80,$88,$80,$BC,$80,$98,$80 ; 碎片位图 3
$5740  80 80 80 80 90 80 F8 80  .byte $80,$80,$80,$80,$90,$80,$F8,$80
$5748  B0 80 80 80 80 80 A0 80  .byte $B0,$80,$80,$80,$80,$80,$A0,$80
$5750  F0 81 E0 80 80 80 80 80  .byte $F0,$81,$E0,$80,$80,$80,$80,$80
$5758  C0 80 E0 83 C0 81 80 80  .byte $C0,$80,$E0,$83,$C0,$81,$80,$80
$5760  80 80 80 81 C0 87 80 83  .byte $80,$80,$80,$81,$C0,$87,$80,$83
$5768  80 80 80 80 80 82 80 8F  .byte $80,$80,$80,$80,$80,$82,$80,$8F
$5770  80 86 80 80 80 80 80 84  .byte $80,$86,$80,$80,$80,$80,$80,$84
$5778  80 9E 80 8C 80 80        .byte $80,$9E,$80,$8C,$80,$80

shrapnel_4:
$577E  88 80 88 80 9C 80 9C 80  .byte $88,$80,$88,$80,$9C,$80,$9C,$80 ; 碎片位图 4
$5786  80 80 C0 80 A0 80 B8 80  .byte $80,$80,$C0,$80,$A0,$80,$B8,$80
$578E  9C 80 80 80 80 80 F0 80  .byte $9C,$80,$80,$80,$80,$80,$F0,$80
$5796  F0 81 F0 82 80 80 80 80  .byte $F0,$81,$F0,$82,$80,$80,$80,$80
$579E  80 80 E0 80 F0 81 C0 81  .byte $80,$80,$E0,$80,$F0,$81,$C0,$81
$57A6  80 80 80 87 C0 83 C0 83  .byte $80,$80,$80,$87,$C0,$83,$C0,$83
$57AE  80 81 80 80 80 80 80 8E  .byte $80,$81,$80,$80,$80,$80,$80,$8E
$57B6  80 8E C0 81 80 80 80 8D  .byte $80,$8E,$C0,$81,$80,$80,$80,$8D
$57BE  80 8E 80 8C 80 80        .byte $80,$8E,$80,$8C,$80,$80

shrapnel_5:
$57C4  BC 80 BC 80 F8 80 BE 80  .byte $BC,$80,$BC,$80,$F8,$80,$BE,$80 ; 碎片位图 5
$57CC  98 80 B8 80 F8 80 F8 80  .byte $98,$80,$B8,$80,$F8,$80,$F8,$80
$57D4  BE 80 8C 80 A0 80 F0 80  .byte $BE,$80,$8C,$80,$A0,$80,$F0,$80
$57DC  F0 81 F0 81 F8 81 80 80  .byte $F0,$81,$F0,$81,$F8,$81,$80,$80
$57E4  E0 83 E0 87 E0 87 F0 87  .byte $E0,$83,$E0,$87,$E0,$87,$F0,$87
$57EC  80 83 C0 87 E0 87 C0 87  .byte $80,$83,$C0,$87,$E0,$87,$C0,$87
$57F4  80 81 80 80 80 8E 80 9F  .byte $80,$81,$80,$80,$80,$8E,$80,$9F
$57FC  C0 8F 80 87 80 80 80 9C  .byte $C0,$8F,$80,$87,$80,$80,$80,$9C
$5804  80 BD 80 9F 80 8F        .byte $80,$BD,$80,$9F,$80,$8F

shrapnel_6:
$580A  BC 80 F0 80 F0 80 BE 80  .byte $BC,$80,$F0,$80,$F0,$80,$BE,$80 ; 碎片位图 6
$5812  9E 80 F8 80 FC 80 E0 80  .byte $9E,$80,$F8,$80,$FC,$80,$E0,$80
$581A  E0 80 F0 80 F8 80 FC 81  .byte $E0,$80,$F0,$80,$F8,$80,$FC,$81
$5822  CC 81 C0 81 C0 80 F0 81  .byte $CC,$81,$C0,$81,$C0,$80,$F0,$81
$582A  F8 83 F8 87 98 86 90 82  .byte $F8,$83,$F8,$87,$98,$86,$90,$82
$5832  C0 87 E0 8F E0 89 E0 81  .byte $C0,$87,$E0,$8F,$E0,$89,$E0,$81
$583A  C0 83 80 87 C0 83 C0 93  .byte $C0,$83,$80,$87,$C0,$83,$C0,$93
$5842  C0 9F 80 87 80 81 80 B3  .byte $C0,$9F,$80,$87,$80,$81,$80,$B3
$584A  80 BB 80 9F 80 8E        .byte $80,$BB,$80,$9F,$80,$8E

shrp_xlo_x8:
$5850  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片 X 低字节×8
$5858  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_xhi:
$585E  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片 X 高字节数组
$5866  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_xvel:
$586C  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片 X 速度数组
$5874  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_y:
$587A  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片 Y 数组
$5882  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_yvel:
$5888  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片 Y 速度
$5890  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_status:
$5896  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片状态
$589E  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_color:
$58A4  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片颜色数组
$58AC  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_old_xlo_x8:
$58B2  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片旧 X 低字节×8
$58BA  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_old_xhi:
$58C0  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片旧 X 高字节
$58C8  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_old_y:
$58CE  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片旧 Y
$58D6  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_old_status:
$58DC  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片旧状态
$58E4  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

shrp_old_color:
$58EA  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 碎片旧颜色
$58F2  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

; ── $58F8  check_sabotage  [sabotage] ──
; Detect breached ground and walk a saboteur toward the gun (hand-written JS).

check_sabotage:
$58F8  AD E8 42  LDA $42E8        ; A ← [gun_destroy_timer $42E8]
$58FB  F0 01     BEQ $58FE        ; 若 Z=1 则跳转 CheckSabotage_NoExplod
$58FD  60        RTS              ; 返回
CheckSabotage_NoExplod:
$58FE  AD 27 5B  LDA $5B27        ; A ← [$5B27]
$5901  D0 6F     BNE $5972        ; 若 Z=0 则跳转 CheckSabotage_SaboAnim
$5903  A9 00     LDA #$00         ; A ← #$00
$5905  8D 28 5B  STA $5B28        ; [sabotage_side $5B28] ← A
$5908  AD F5 43  LDA $43F5        ; A ← [$43F5]
$590B  C9 04     CMP #$04         ; 比较 A 与 #$04
$590D  B0 34     BCS $5943        ; 若 C=1 则跳转 CheckSabotage_SaboLeft
$590F  AD FA 43  LDA $43FA        ; A ← [$43FA]
$5912  C9 04     CMP #$04         ; 比较 A 与 #$04
$5914  B0 31     BCS $5947        ; 若 C=1 则跳转 CheckSabotage_SaboRight
$5916  AD F4 43  LDA $43F4        ; A ← [$43F4]
$5919  C9 03     CMP #$03         ; 比较 A 与 #$03
$591B  B0 26     BCS $5943        ; 若 C=1 则跳转 CheckSabotage_SaboLeft
$591D  AD FB 43  LDA $43FB        ; A ← [$43FB]
$5920  C9 03     CMP #$03         ; 比较 A 与 #$03
$5922  B0 23     BCS $5947        ; 若 C=1 则跳转 CheckSabotage_SaboRight
$5924  A2 0F     LDX #$0F         ; X ← #$0F
$5926  A9 00     LDA #$00         ; A ← #$00
CheckSabotage_Loop_5928:
$5928  18        CLC              ; 清进位 C
$5929  7D FA 43  ADC $43FA,X      ; A ← A + [$43FA+X] + C
$592C  CA        DEX              ; X ← X-1
$592D  D0 F9     BNE $5928        ; 若 Z=0 则跳转 CheckSabotage_Loop_5928
$592F  C9 04     CMP #$04         ; 比较 A 与 #$04
$5931  B0 14     BCS $5947        ; 若 C=1 则跳转 CheckSabotage_SaboRight
$5933  A2 0F     LDX #$0F         ; X ← #$0F
$5935  A9 00     LDA #$00         ; A ← #$00
CheckSabotage_Loop_5937:
$5937  18        CLC              ; 清进位 C
$5938  7D E5 43  ADC $43E5,X      ; A ← A + [ground_height_0 $43E5+X] + C
$593B  CA        DEX              ; X ← X-1
$593C  D0 F9     BNE $5937        ; 若 Z=0 则跳转 CheckSabotage_Loop_5937
$593E  C9 04     CMP #$04         ; 比较 A 与 #$04
$5940  B0 01     BCS $5943        ; 若 C=1 则跳转 CheckSabotage_SaboLeft
CheckSabotage_Return:
$5942  60        RTS              ; 返回
CheckSabotage_SaboLeft:
$5943  A9 01     LDA #$01         ; A ← #$01
$5945  10 02     BPL $5949        ; 若 N=0 则跳转 CheckSabotage_SaboComm
CheckSabotage_SaboRight:
$5947  A9 02     LDA #$02         ; A ← #$02
CheckSabotage_SaboComm:
$5949  8D 28 5B  STA $5B28        ; [sabotage_side $5B28] ← A
$594C  A2 00     LDX #$00         ; X ← #$00
CheckSabotage_Loop_594E:
$594E  BD 6D 43  LDA $436D,X      ; A ← [para_status $436D+X]
$5951  1D 6E 43  ORA $436E,X      ; A ← A | [para_old_status $436E+X]
$5954  0D D5 42  ORA $42D5        ; A ← A | [$42D5]
$5957  0D 29 64  ORA $6429        ; A ← A | [$6429]
$595A  D0 E6     BNE $5942        ; 若 Z=0 则跳转 CheckSabotage_Return
$595C  8A        TXA              ; A ← X
$595D  18        CLC              ; 清进位 C
$595E  69 05     ADC #$05         ; A ← A + #$05 + C
$5960  AA        TAX              ; X ← A
$5961  E0 28     CPX #$28         ; 比较 X 与 #$28
$5963  90 E9     BCC $594E        ; 若 C=0 则跳转 CheckSabotage_Loop_594E
$5965  A9 01     LDA #$01         ; A ← #$01
$5967  8D 27 5B  STA $5B27        ; [$5B27] ← A
$596A  A9 00     LDA #$00         ; A ← #$00
$596C  8D 26 5B  STA $5B26        ; [para_horiz_mvmt $5B26] ← A
$596F  8D 2D 5B  STA $5B2D        ; [para_extra_drop $5B2D] ← A
CheckSabotage_SaboAnim:
$5972  AD 2D 5B  LDA $5B2D        ; A ← [para_extra_drop $5B2D]
$5975  0D 26 5B  ORA $5B26        ; A ← A | [para_horiz_mvmt $5B26]
$5978  D0 7F     BNE $59F9        ; 若 Z=0 则跳转 CheckSabotage_UpdateAnim
$597A  AD 28 5B  LDA $5B28        ; A ← [sabotage_side $5B28]
$597D  C9 01     CMP #$01         ; 比较 A 与 #$01
$597F  D0 1E     BNE $599F        ; 若 Z=0 则跳转 CheckSabotage_OnRight_599F
$5981  A2 11     LDX #$11         ; X ← #$11
CheckSabotage_Loop_5983:
$5983  CA        DEX              ; X ← X-1
$5984  BD E5 43  LDA $43E5,X      ; A ← [ground_height_0 $43E5+X]
$5987  F0 FA     BEQ $5983        ; 若 Z=1 则跳转 CheckSabotage_Loop_5983
$5989  38        SEC              ; 置进位 C
$598A  FD E6 43  SBC $43E6,X      ; A ← A - [ground_height_1 $43E6+X] - (1-C)
$598D  90 F4     BCC $5983        ; 若 C=0 则跳转 CheckSabotage_Loop_5983
$598F  E0 10     CPX #$10         ; 比较 X 与 #$10
$5991  D0 06     BNE $5999        ; 若 Z=0 则跳转 CheckSabotage_NeedMove
CheckSabotage_ExplodeGun:
$5993  A9 FF     LDA #$FF         ; A ← #$FF
$5995  8D E8 42  STA $42E8        ; [gun_destroy_timer $42E8] ← A
$5998  60        RTS              ; 返回
CheckSabotage_NeedMove:
$5999  FE E6 43  INC $43E6,X      ; [ground_height_1 $43E6+X] ← [ground_height_1 $43E6+X]+1
$599C  4C B4 59  JMP $59B4        ; 跳转 CheckSabotage_PrepAnim
CheckSabotage_OnRight_599F:
$599F  A2 14     LDX #$14         ; X ← #$14
CheckSabotage_Loop_59A1:
$59A1  E8        INX              ; X ← X+1
$59A2  BD E5 43  LDA $43E5,X      ; A ← [ground_height_0 $43E5+X]
$59A5  F0 FA     BEQ $59A1        ; 若 Z=1 则跳转 CheckSabotage_Loop_59A1
$59A7  38        SEC              ; 置进位 C
$59A8  FD E4 43  SBC $43E4,X      ; A ← A - [$43E4+X] - (1-C)
$59AB  90 F4     BCC $59A1        ; 若 C=0 则跳转 CheckSabotage_Loop_59A1
$59AD  E0 15     CPX #$15         ; 比较 X 与 #$15
$59AF  F0 E2     BEQ $5993        ; 若 Z=1 则跳转 CheckSabotage_ExplodeGun
$59B1  FE E4 43  INC $43E4,X      ; [$43E4+X] ← [$43E4+X]+1
CheckSabotage_PrepAnim:
$59B4  A0 00     LDY #$00         ; Y ← #$00
$59B6  8C 2A 5B  STY $5B2A        ; [parwalk_x_lo $5B2A] ← Y
$59B9  A0 07     LDY #$07         ; Y ← #$07
$59BB  8C 26 5B  STY $5B26        ; [para_horiz_mvmt $5B26] ← Y
$59BE  8E 29 5B  STX $5B29        ; [parwalk_x_hi $5B29] ← X
$59C1  DE E5 43  DEC $43E5,X      ; [ground_height_0 $43E5+X] ← [ground_height_0 $43E5+X]-1
$59C4  8D 2C 5B  STA $5B2C        ; [$5B2C] ← A
$59C7  F0 09     BEQ $59D2        ; 若 Z=1 则跳转 CheckSabotage_GotHeight
$59C9  C9 01     CMP #$01         ; 比较 A 与 #$01
$59CB  D0 05     BNE $59D2        ; 若 Z=0 则跳转 CheckSabotage_GotHeight
$59CD  A0 03     LDY #$03         ; Y ← #$03
$59CF  8C 2C 5B  STY $5B2C        ; [$5B2C] ← Y
CheckSabotage_GotHeight:
$59D2  38        SEC              ; 置进位 C
$59D3  E9 02     SBC #$02         ; A ← A - #$02 - (1-C)
$59D5  30 15     BMI $59EC        ; 若 N=1 则跳转 CheckSabotage_SimpleMove
$59D7  8D 2D 5B  STA $5B2D        ; [para_extra_drop $5B2D] ← A
$59DA  0E 2D 5B  ASL $5B2D        ; [para_extra_drop $5B2D] ← 左移一位
$59DD  0E 2D 5B  ASL $5B2D        ; [para_extra_drop $5B2D] ← 左移一位
$59E0  18        CLC              ; 清进位 C
$59E1  6D 2D 5B  ADC $5B2D        ; A ← A + [para_extra_drop $5B2D] + C
$59E4  8D 2D 5B  STA $5B2D        ; [para_extra_drop $5B2D] ← A
$59E7  A9 02     LDA #$02         ; A ← #$02
$59E9  8D 2C 5B  STA $5B2C        ; [$5B2C] ← A
CheckSabotage_SimpleMove:
$59EC  BD E5 43  LDA $43E5,X      ; A ← [ground_height_0 $43E5+X]
$59EF  AA        TAX              ; X ← A
$59F0  BD 4A 4D  LDA $4D4A,X      ; A ← [para_stop_row $4D4A+X]
$59F3  18        CLC              ; 清进位 C
$59F4  69 04     ADC #$04         ; A ← A + #$04 + C
$59F6  8D 2B 5B  STA $5B2B        ; [parwalk_y $5B2B] ← A
CheckSabotage_UpdateAnim:
$59F9  20 6B 5A  JSR $5A6B        ; 调用 draw_walking_para
$59FC  AC 26 5B  LDY $5B26        ; Y ← [para_horiz_mvmt $5B26]
$59FF  F0 58     BEQ $5A59        ; 若 Z=1 则跳转 CheckSabotage_MoveDown
$5A01  CE 26 5B  DEC $5B26        ; [para_horiz_mvmt $5B26] ← [para_horiz_mvmt $5B26]-1
$5A04  AD 2C 5B  LDA $5B2C        ; A ← [$5B2C]
$5A07  C9 01     CMP #$01         ; 比较 A 与 #$01
$5A09  90 12     BCC $5A1D        ; 若 C=0 则跳转 CheckSabotage_Set0
$5A0B  F0 16     BEQ $5A23        ; 若 Z=1 则跳转 CheckSabotage_Set1
$5A0D  C9 03     CMP #$03         ; 比较 A 与 #$03
$5A0F  D0 06     BNE $5A17        ; 若 Z=0 则跳转 CheckSabotage_Set2
CheckSabotage_Set3:
$5A11  B9 3B 5B  LDA $5B3B,Y      ; A ← [$5B3B+Y]
$5A14  4C 26 5A  JMP $5A26        ; 跳转 CheckSabotage_GotSet
CheckSabotage_Set2:
$5A17  B9 42 5B  LDA $5B42,Y      ; A ← [$5B42+Y]
$5A1A  4C 26 5A  JMP $5A26        ; 跳转 CheckSabotage_GotSet
CheckSabotage_Set0:
$5A1D  B9 2D 5B  LDA $5B2D,Y      ; A ← [para_extra_drop $5B2D+Y]
$5A20  4C 26 5A  JMP $5A26        ; 跳转 CheckSabotage_GotSet
CheckSabotage_Set1:
$5A23  B9 34 5B  LDA $5B34,Y      ; A ← [$5B34+Y]
CheckSabotage_GotSet:
$5A26  18        CLC              ; 清进位 C
$5A27  6D 2B 5B  ADC $5B2B        ; A ← A + [parwalk_y $5B2B] + C
$5A2A  8D 2B 5B  STA $5B2B        ; [parwalk_y $5B2B] ← A
$5A2D  AD 28 5B  LDA $5B28        ; A ← [sabotage_side $5B28]
$5A30  C9 01     CMP #$01         ; 比较 A 与 #$01
$5A32  D0 15     BNE $5A49        ; 若 Z=0 则跳转 CheckSabotage_OnRight_5A49
$5A34  EE 2A 5B  INC $5B2A        ; [parwalk_x_lo $5B2A] ← [parwalk_x_lo $5B2A]+1
$5A37  AD 2A 5B  LDA $5B2A        ; A ← [parwalk_x_lo $5B2A]
$5A3A  C9 07     CMP #$07         ; 比较 A 与 #$07
$5A3C  D0 29     BNE $5A67        ; 若 Z=0 则跳转 CheckSabotage_DoDraw
$5A3E  EE 29 5B  INC $5B29        ; [parwalk_x_hi $5B29] ← [parwalk_x_hi $5B29]+1
$5A41  A9 00     LDA #$00         ; A ← #$00
$5A43  8D 2A 5B  STA $5B2A        ; [parwalk_x_lo $5B2A] ← A
$5A46  4C 67 5A  JMP $5A67        ; 跳转 CheckSabotage_DoDraw
CheckSabotage_OnRight_5A49:
$5A49  CE 2A 5B  DEC $5B2A        ; [parwalk_x_lo $5B2A] ← [parwalk_x_lo $5B2A]-1
$5A4C  10 19     BPL $5A67        ; 若 N=0 则跳转 CheckSabotage_DoDraw
$5A4E  CE 29 5B  DEC $5B29        ; [parwalk_x_hi $5B29] ← [parwalk_x_hi $5B29]-1
$5A51  A9 06     LDA #$06         ; A ← #$06
$5A53  8D 2A 5B  STA $5B2A        ; [parwalk_x_lo $5B2A] ← A
$5A56  4C 67 5A  JMP $5A67        ; 跳转 CheckSabotage_DoDraw
CheckSabotage_MoveDown:
$5A59  EE 2B 5B  INC $5B2B        ; [parwalk_y $5B2B] ← [parwalk_y $5B2B]+1
$5A5C  CE 2D 5B  DEC $5B2D        ; [para_extra_drop $5B2D] ← [para_extra_drop $5B2D]-1
$5A5F  F0 06     BEQ $5A67        ; 若 Z=1 则跳转 CheckSabotage_DoDraw
$5A61  EE 2B 5B  INC $5B2B        ; [parwalk_y $5B2B] ← [parwalk_y $5B2B]+1
$5A64  CE 2D 5B  DEC $5B2D        ; [para_extra_drop $5B2D] ← [para_extra_drop $5B2D]-1
CheckSabotage_DoDraw:
$5A67  20 6B 5A  JSR $5A6B        ; 调用 draw_walking_para
$5A6A  60        RTS              ; 返回

; ── $5A6B  draw_walking_para  [sabotage] ──
; XOR draw the walking trooper animation frames (hand-written JS).

draw_walking_para:
$5A6B  AD 2A 5B  LDA $5B2A        ; A ← [parwalk_x_lo $5B2A]
$5A6E  0A        ASL A            ; A ← 左移一位
$5A6F  AA        TAX              ; X ← A
$5A70  BD 4A 5B  LDA $5B4A,X      ; A ← [para_addrs $5B4A+X]
$5A73  85 76     STA $76          ; [$0076] ← A
$5A75  BD 4B 5B  LDA $5B4B,X      ; A ← [$5B4B+X]
$5A78  85 77     STA $77          ; [$0077] ← A
$5A7A  A0 0B     LDY #$0B         ; Y ← #$0B
DrawWalkingPara_Loop:
$5A7C  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5A7E  99 58 5B  STA $5B58,Y      ; [para_img_tmp $5B58+Y] ← A
$5A81  88        DEY              ; Y ← Y-1
$5A82  10 F8     BPL $5A7C        ; 若 N=0 则跳转 DrawWalkingPara_Loop
$5A84  AE 2B 5B  LDX $5B2B        ; X ← [parwalk_y $5B2B]
$5A87  AC 29 5B  LDY $5B29        ; Y ← [parwalk_x_hi $5B29]
$5A8A  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$5A8D  85 77     STA $77          ; [$0077] ← A
$5A8F  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5A92  85 76     STA $76          ; [$0076] ← A
$5A94  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5A96  4D 58 5B  EOR $5B58        ; A ← A ^ [para_img_tmp $5B58]
$5A99  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5A9B  C8        INY              ; Y ← Y+1
$5A9C  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5A9E  4D 59 5B  EOR $5B59        ; A ← A ^ [$5B59]
$5AA1  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5AA3  88        DEY              ; Y ← Y-1
$5AA4  BD 5F 4D  LDA $4D5F,X      ; A ← [$4D5F+X]
$5AA7  85 77     STA $77          ; [$0077] ← A
$5AA9  BD 1F 4E  LDA $4E1F,X      ; A ← [$4E1F+X]
$5AAC  85 76     STA $76          ; [$0076] ← A
$5AAE  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AB0  4D 5A 5B  EOR $5B5A        ; A ← A ^ [$5B5A]
$5AB3  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5AB5  C8        INY              ; Y ← Y+1
$5AB6  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AB8  4D 5B 5B  EOR $5B5B        ; A ← A ^ [$5B5B]
$5ABB  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5ABD  88        DEY              ; Y ← Y-1
$5ABE  BD 60 4D  LDA $4D60,X      ; A ← [$4D60+X]
$5AC1  85 77     STA $77          ; [$0077] ← A
$5AC3  BD 20 4E  LDA $4E20,X      ; A ← [$4E20+X]
$5AC6  85 76     STA $76          ; [$0076] ← A
$5AC8  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5ACA  4D 5C 5B  EOR $5B5C        ; A ← A ^ [$5B5C]
$5ACD  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5ACF  C8        INY              ; Y ← Y+1
$5AD0  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AD2  4D 5D 5B  EOR $5B5D        ; A ← A ^ [$5B5D]
$5AD5  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5AD7  88        DEY              ; Y ← Y-1
$5AD8  BD 61 4D  LDA $4D61,X      ; A ← [$4D61+X]
$5ADB  85 77     STA $77          ; [$0077] ← A
$5ADD  BD 21 4E  LDA $4E21,X      ; A ← [$4E21+X]
$5AE0  85 76     STA $76          ; [$0076] ← A
$5AE2  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AE4  4D 5E 5B  EOR $5B5E        ; A ← A ^ [$5B5E]
$5AE7  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5AE9  C8        INY              ; Y ← Y+1
$5AEA  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AEC  4D 5F 5B  EOR $5B5F        ; A ← A ^ [$5B5F]
$5AEF  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5AF1  88        DEY              ; Y ← Y-1
$5AF2  BD 62 4D  LDA $4D62,X      ; A ← [$4D62+X]
$5AF5  85 77     STA $77          ; [$0077] ← A
$5AF7  BD 22 4E  LDA $4E22,X      ; A ← [$4E22+X]
$5AFA  85 76     STA $76          ; [$0076] ← A
$5AFC  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5AFE  4D 60 5B  EOR $5B60        ; A ← A ^ [$5B60]
$5B01  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5B03  C8        INY              ; Y ← Y+1
$5B04  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5B06  4D 61 5B  EOR $5B61        ; A ← A ^ [$5B61]
$5B09  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5B0B  88        DEY              ; Y ← Y-1
$5B0C  BD 63 4D  LDA $4D63,X      ; A ← [$4D63+X]
$5B0F  85 77     STA $77          ; [$0077] ← A
$5B11  BD 23 4E  LDA $4E23,X      ; A ← [$4E23+X]
$5B14  85 76     STA $76          ; [$0076] ← A
$5B16  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5B18  4D 62 5B  EOR $5B62        ; A ← A ^ [$5B62]
$5B1B  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5B1D  C8        INY              ; Y ← Y+1
$5B1E  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$5B20  4D 63 5B  EOR $5B63        ; A ← A ^ [$5B63]
$5B23  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5B25  60        RTS              ; 返回

para_horiz_mvmt:
$5B26  00 00                    .byte $00,$00 ; 伞兵水平移动量

sabotage_side:
$5B28  00                       .byte $00 ; 破坏动画方向

parwalk_x_hi:
$5B29  00                       .byte $00 ; 行走伞兵 X 高字节

parwalk_x_lo:
$5B2A  00                       .byte $00 ; 行走伞兵 X 低字节

parwalk_y:
$5B2B  00 00                    .byte $00,$00 ; 行走伞兵 Y

para_extra_drop:
$5B2D  00                       .byte $00 ; 伞兵额外下落量

para_ymove_0:
$5B2E  01 01 00 FF FE FE FE     .byte $01,$01,$00,$FF,$FE,$FE,$FE ; 伞兵 Y 移动表 0

para_ymove_1:
$5B35  00 00 00 00 00 00 00     .byte $00,$00,$00,$00,$00,$00,$00 ; 伞兵 Y 移动表 1

para_ymove_3:
$5B3C  02 02 01 00 FF FE FE     .byte $02,$02,$01,$00,$FF,$FE,$FE ; 伞兵 Y 移动表 3

para_ymove_2:
$5B43  02 02 02 01 00 FF FF     .byte $02,$02,$02,$01,$00,$FF,$FF ; 伞兵 Y 移动表 2

para_addrs:
$5B4A  64 5B 70 5B 7C 5B 88 5B  .byte $64,$5B,$70,$5B,$7C,$5B,$88,$5B ; 伞兵动画帧地址表  "d[p[|["
$5B52  94 5B A0 5B AC 5B        .byte $94,$5B,$A0,$5B,$AC,$5B ; "[ [,["

para_img_tmp:
$5B58  00 00 00 00 00 00 00 00  .byte $00,$00,$00,$00,$00,$00,$00,$00 ; 当前伞兵动画帧缓冲
$5B60  00 00 00 00              .byte $00,$00,$00,$00

trooper_0:
$5B64  08 00 3E 00 5D 00 1C 00  .byte $08,$00,$3E,$00,$5D,$00,$1C,$00 ; 行走伞兵动画帧 0
$5B6C  14 00 22 00              .byte $14,$00,$22,$00

trooper_1:
$5B70  10 00 7C 00 3A 01 38 00  .byte $10,$00,$7C,$00,$3A,$01,$38,$00 ; 行走伞兵动画帧 1
$5B78  28 00 48 00              .byte $28,$00,$48,$00

trooper_2:
$5B7C  20 00 78 01 74 02 70 00  .byte $20,$00,$78,$01,$74,$02,$70,$00 ; 行走伞兵动画帧 2
$5B84  50 00 48 00              .byte $50,$00,$48,$00

trooper_3:
$5B88  40 00 70 03 68 05 60 01  .byte $40,$00,$70,$03,$68,$05,$60,$01 ; 行走伞兵动画帧 3
$5B90  20 01 20 02              .byte $20,$01,$20,$02

trooper_4:
$5B94  00 01 60 07 50 0B 40 03  .byte $00,$01,$60,$07,$50,$0B,$40,$03 ; 行走伞兵动画帧 4
$5B9C  40 02 20 02              .byte $40,$02,$20,$02

trooper_5:
$5BA0  00 02 40 0F 20 17 00 07  .byte $00,$02,$40,$0F,$20,$17,$00,$07 ; 行走伞兵动画帧 5
$5BA8  00 05 00 09              .byte $00,$05,$00,$09

trooper_6:
$5BAC  00 04 00 1F 40 2E 00 0E  .byte $00,$04,$00,$1F,$40,$2E,$00,$0E ; 行走伞兵动画帧 6
$5BB4  00 0A 00 11              .byte $00,$0A,$00,$11

; ── $5BB8  increase_score  [score] ──
; Add BCD score and redraw the scoreboard (hand-written JS).

increase_score:
$5BB8  8D E4 5B  STA $5BE4        ; [score_change $5BE4] ← A
$5BBB  8E E5 5B  STX $5BE5        ; [$5BE5] ← X
$5BBE  4D E4 42  EOR $42E4        ; A ← A ^ [rng_state $42E4]
$5BC1  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$5BC4  20 12 5C  JSR $5C12        ; 调用 do_draw_score
$5BC7  F8        SED              ; 置十进制模式
$5BC8  18        CLC              ; 清进位 C
$5BC9  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$5BCC  6D E4 5B  ADC $5BE4        ; A ← A + [score_change $5BE4] + C
$5BCF  8D EB 42  STA $42EB        ; [cur_score $42EB] ← A
$5BD2  AD EC 42  LDA $42EC        ; A ← [$42EC]
$5BD5  6D E5 5B  ADC $5BE5        ; A ← A + [$5BE5] + C
$5BD8  8D EC 42  STA $42EC        ; [$42EC] ← A
$5BDB  D8        CLD              ; 清十进制模式
DrawScore:
$5BDC  20 12 5C  JSR $5C12        ; 调用 do_draw_score
$5BDF  60        RTS              ; 返回

score_tmp:
$5BE0  00 00                    .byte $00,$00 ; 分数 BCD 临时值

score_lz_flag:
$5BE2  00 00                    .byte $00,$00 ; 前导零抑制标志

score_change:
$5BE4  00 00                    .byte $00,$00 ; 分数变化量

; ── $5BE6  reduce_score  [score] ──
; Subtract BCD score, clamp at zero, redraw (hand-written JS).

reduce_score:
$5BE6  8D E4 5B  STA $5BE4        ; [score_change $5BE4] ← A
$5BE9  8E E5 5B  STX $5BE5        ; [$5BE5] ← X
$5BEC  20 12 5C  JSR $5C12        ; 调用 do_draw_score
$5BEF  F8        SED              ; 置十进制模式
$5BF0  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$5BF3  38        SEC              ; 置进位 C
$5BF4  ED E4 5B  SBC $5BE4        ; A ← A - [score_change $5BE4] - (1-C)
$5BF7  8D EB 42  STA $42EB        ; [cur_score $42EB] ← A
$5BFA  AD EC 42  LDA $42EC        ; A ← [$42EC]
$5BFD  ED E5 5B  SBC $5BE5        ; A ← A - [$5BE5] - (1-C)
$5C00  8D EC 42  STA $42EC        ; [$42EC] ← A
$5C03  D8        CLD              ; 清十进制模式
$5C04  B0 08     BCS $5C0E        ; 若 C=1 则跳转 ReduceScore_NonNeg
$5C06  A9 00     LDA #$00         ; A ← #$00
$5C08  8D EB 42  STA $42EB        ; [cur_score $42EB] ← A
$5C0B  8D EC 42  STA $42EC        ; [$42EC] ← A
ReduceScore_NonNeg:
$5C0E  20 12 5C  JSR $5C12        ; 调用 do_draw_score
$5C11  60        RTS              ; 返回

; ── $5C12  do_draw_score  [score] ──
; Convert score to four BCD digits and XOR glyphs into the HIRES scoreboard (hand-written JS).

do_draw_score:
$5C12  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$5C15  8D E0 5B  STA $5BE0        ; [score_tmp $5BE0] ← A
$5C18  AD EC 42  LDA $42EC        ; A ← [$42EC]
$5C1B  8D E1 5B  STA $5BE1        ; [$5BE1] ← A
$5C1E  A0 11     LDY #$11         ; Y ← #$11
$5C20  A9 00     LDA #$00         ; A ← #$00
$5C22  8D E2 5B  STA $5BE2        ; [score_lz_flag $5BE2] ← A
DoDrawScore_DigitLoop:
$5C25  A9 00     LDA #$00         ; A ← #$00
$5C27  2E E0 5B  ROL $5BE0        ; [score_tmp $5BE0] ← 循环左移一位
$5C2A  2E E1 5B  ROL $5BE1        ; [$5BE1] ← 循环左移一位
$5C2D  2A        ROL A            ; A ← 循环左移一位
$5C2E  2E E0 5B  ROL $5BE0        ; [score_tmp $5BE0] ← 循环左移一位
$5C31  2E E1 5B  ROL $5BE1        ; [$5BE1] ← 循环左移一位
$5C34  2A        ROL A            ; A ← 循环左移一位
$5C35  2E E0 5B  ROL $5BE0        ; [score_tmp $5BE0] ← 循环左移一位
$5C38  2E E1 5B  ROL $5BE1        ; [$5BE1] ← 循环左移一位
$5C3B  2A        ROL A            ; A ← 循环左移一位
$5C3C  2E E0 5B  ROL $5BE0        ; [score_tmp $5BE0] ← 循环左移一位
$5C3F  2E E1 5B  ROL $5BE1        ; [$5BE1] ← 循环左移一位
$5C42  2A        ROL A            ; A ← 循环左移一位
$5C43  0A        ASL A            ; A ← 左移一位
$5C44  0A        ASL A            ; A ← 左移一位
$5C45  0A        ASL A            ; A ← 左移一位
$5C46  AA        TAX              ; X ← A
$5C47  D0 09     BNE $5C52        ; 若 Z=0 则跳转 DoDrawScore_NonZero
$5C49  C0 14     CPY #$14         ; 比较 Y 与 #$14
$5C4B  F0 0A     BEQ $5C57        ; 若 Z=1 则跳转 DoDrawScore_DoDraw
$5C4D  AD E2 5B  LDA $5BE2        ; A ← [score_lz_flag $5BE2]
$5C50  F0 44     BEQ $5C96        ; 若 Z=1 则跳转 DoDrawScore_Next
DoDrawScore_NonZero:
$5C52  A9 01     LDA #$01         ; A ← #$01
$5C54  8D E2 5B  STA $5BE2        ; [score_lz_flag $5BE2] ← A
DoDrawScore_DoDraw:
$5C57  BD 9D 5C  LDA $5C9D,X      ; A ← [number_glyphs $5C9D+X]
$5C5A  59 50 33  EOR $3350,Y      ; A ← A ^ [$3350+Y]
$5C5D  99 50 33  STA $3350,Y      ; [$3350+Y] ← A
$5C60  BD 9E 5C  LDA $5C9E,X      ; A ← [$5C9E+X]
$5C63  59 50 37  EOR $3750,Y      ; A ← A ^ [$3750+Y]
$5C66  99 50 37  STA $3750,Y      ; [$3750+Y] ← A
$5C69  BD 9F 5C  LDA $5C9F,X      ; A ← [$5C9F+X]
$5C6C  59 50 3B  EOR $3B50,Y      ; A ← A ^ [$3B50+Y]
$5C6F  99 50 3B  STA $3B50,Y      ; [$3B50+Y] ← A
$5C72  BD A0 5C  LDA $5CA0,X      ; A ← [$5CA0+X]
$5C75  59 50 3F  EOR $3F50,Y      ; A ← A ^ [$3F50+Y]
$5C78  99 50 3F  STA $3F50,Y      ; [$3F50+Y] ← A
$5C7B  BD A1 5C  LDA $5CA1,X      ; A ← [$5CA1+X]
$5C7E  59 D0 23  EOR $23D0,Y      ; A ← A ^ [$23D0+Y]
$5C81  99 D0 23  STA $23D0,Y      ; [$23D0+Y] ← A
$5C84  BD A2 5C  LDA $5CA2,X      ; A ← [$5CA2+X]
$5C87  59 D0 27  EOR $27D0,Y      ; A ← A ^ [$27D0+Y]
$5C8A  99 D0 27  STA $27D0,Y      ; [$27D0+Y] ← A
$5C8D  BD A3 5C  LDA $5CA3,X      ; A ← [$5CA3+X]
$5C90  59 D0 2B  EOR $2BD0,Y      ; A ← A ^ [$2BD0+Y]
$5C93  99 D0 2B  STA $2BD0,Y      ; [$2BD0+Y] ← A
DoDrawScore_Next:
$5C96  C8        INY              ; Y ← Y+1
$5C97  C0 15     CPY #$15         ; 比较 Y 与 #$15
$5C99  90 8A     BCC $5C25        ; 若 C=0 则跳转 DoDrawScore_DigitLoop
$5C9B  60        RTS              ; 返回
$5C9C  7F                       .byte $7F

number_glyphs:
$5C9D  1C 22 22 22 22 22 1C 7F  .byte $1C,$22,$22,$22,$22,$22,$1C,$7F ; 数字 0-9 的字模  """""""
$5CA5  08 0C 08 08 08 08 1C 7F  .byte $08,$0C,$08,$08,$08,$08,$1C,$7F
$5CAD  1C 22 20 10 08 04 3E 7F  .byte $1C,$22,$20,$10,$08,$04,$3E,$7F
$5CB5  1C 22 20 1C 20 22 1C 7F  .byte $1C,$22,$20,$1C,$20,$22,$1C,$7F
$5CBD  10 18 14 12 3E 10 10 7F  .byte $10,$18,$14,$12,$3E,$10,$10,$7F
$5CC5  3E 02 02 1E 20 20 1E 7F  .byte $3E,$02,$02,$1E,$20,$20,$1E,$7F
$5CCD  1C 22 02 1E 22 22 1C 7F  .byte $1C,$22,$02,$1E,$22,$22,$1C,$7F
$5CD5  3E 20 10 08 04 04 04 7F  .byte $3E,$20,$10,$08,$04,$04,$04,$7F
$5CDD  1C 22 22 1C 22 22 1C 7F  .byte $1C,$22,$22,$1C,$22,$22,$1C,$7F
$5CE5  1C 22 22 3C 20 22 1C     .byte $1C,$22,$22,$3C,$20,$22,$1C ; """< ""

; ── $5CEC  init_game  [init] ──
; Clear entities, ground, playfield and draw the initial score (hand-written JS).

init_game:
$5CEC  A2 48     LDX #$48         ; X ← #$48
$5CEE  A9 00     LDA #$00         ; A ← #$00
InitGame_Loop_5CF0:
$5CF0  9D F4 42  STA $42F4,X      ; [shell_base $42F4+X] ← A
$5CF3  CA        DEX              ; X ← X-1
$5CF4  D0 FA     BNE $5CF0        ; 若 Z=0 则跳转 InitGame_Loop_5CF0
$5CF6  A2 01     LDX #$01         ; X ← #$01
InitGame_Loop_5CF8:
$5CF8  9D 49 6B  STA $6B49,X      ; [bomb_old_status $6B49+X] ← A
$5CFB  9D 4B 6B  STA $6B4B,X      ; [bomb_old_x_lo $6B4B+X] ← A
$5CFE  9D 4D 6B  STA $6B4D,X      ; [bomb_old_x_hi $6B4D+X] ← A
$5D01  9D 4F 6B  STA $6B4F,X      ; [bomb_old_y $6B4F+X] ← A
$5D04  9D 51 6B  STA $6B51,X      ; [bomb_status $6B51+X] ← A
$5D07  9D 53 6B  STA $6B53,X      ; [bomb_x_lo $6B53+X] ← A
$5D0A  9D 55 6B  STA $6B55,X      ; [bomb_x_hi $6B55+X] ← A
$5D0D  9D 57 6B  STA $6B57,X      ; [bomb_y $6B57+X] ← A
$5D10  CA        DEX              ; X ← X-1
$5D11  10 E5     BPL $5CF8        ; 若 N=0 则跳转 InitGame_Loop_5CF8
$5D13  A2 28     LDX #$28         ; X ← #$28
$5D15  A9 00     LDA #$00         ; A ← #$00
InitGame_Loop_5D17:
$5D17  9D 44 43  STA $4344,X      ; [flier_base $4344+X] ← A
$5D1A  CA        DEX              ; X ← X-1
$5D1B  D0 FA     BNE $5D17        ; 若 Z=0 则跳转 InitGame_Loop_5D17
$5D1D  A2 0D     LDX #$0D         ; X ← #$0D
InitGame_Loop_5D1F:
$5D1F  A9 00     LDA #$00         ; A ← #$00
$5D21  9D A4 58  STA $58A4,X      ; [shrp_color $58A4+X] ← A
$5D24  9D EA 58  STA $58EA,X      ; [shrp_old_color $58EA+X] ← A
$5D27  9D 96 58  STA $5896,X      ; [shrp_status $5896+X] ← A
$5D2A  9D DC 58  STA $58DC,X      ; [shrp_old_status $58DC+X] ← A
$5D2D  9D 6C 58  STA $586C,X      ; [shrp_xvel $586C+X] ← A
$5D30  9D 88 58  STA $5888,X      ; [shrp_yvel $5888+X] ← A
$5D33  A9 03     LDA #$03         ; A ← #$03
$5D35  9D 7A 58  STA $587A,X      ; [shrp_y $587A+X] ← A
$5D38  9D CE 58  STA $58CE,X      ; [shrp_old_y $58CE+X] ← A
$5D3B  9D 5E 58  STA $585E,X      ; [shrp_xhi $585E+X] ← A
$5D3E  9D 5E 58  STA $585E,X      ; [shrp_xhi $585E+X] ← A
$5D41  9D B2 58  STA $58B2,X      ; [shrp_old_xlo_x8 $58B2+X] ← A
$5D44  9D C0 58  STA $58C0,X      ; [shrp_old_xhi $58C0+X] ← A
$5D47  CA        DEX              ; X ← X-1
$5D48  10 D5     BPL $5D1F        ; 若 N=0 则跳转 InitGame_Loop_5D1F
$5D4A  A9 34     LDA #$34         ; A ← #$34
$5D4C  8D EA 42  STA $42EA        ; [cur_gun_angle $42EA] ← A
$5D4F  A9 00     LDA #$00         ; A ← #$00
$5D51  8D E8 42  STA $42E8        ; [gun_destroy_timer $42E8] ← A
$5D54  8D 28 5B  STA $5B28        ; [sabotage_side $5B28] ← A
$5D57  8D 27 5B  STA $5B27        ; [$5B27] ← A
$5D5A  8D 5B 6C  STA $6C5B        ; [$6C5B] ← A
$5D5D  A9 00     LDA #$00         ; A ← #$00
$5D5F  A2 24     LDX #$24         ; X ← #$24
InitGame_Loop_5D61:
$5D61  9D E5 43  STA $43E5,X      ; [ground_height_0 $43E5+X] ← A
$5D64  9D BD 43  STA $43BD,X      ; [unused_43bd? $43BD+X] ← A
$5D67  CA        DEX              ; X ← X-1
$5D68  D0 F7     BNE $5D61        ; 若 Z=0 则跳转 InitGame_Loop_5D61
$5D6A  A9 04     LDA #$04         ; A ← #$04
$5D6C  8D F6 43  STA $43F6        ; [$43F6] ← A
$5D6F  8D F7 43  STA $43F7        ; [$43F7] ← A
$5D72  8D F8 43  STA $43F8        ; [$43F8] ← A
$5D75  8D F9 43  STA $43F9        ; [$43F9] ← A
$5D78  A9 03     LDA #$03         ; A ← #$03
$5D7A  8D F5 43  STA $43F5        ; [$43F5] ← A
$5D7D  8D FA 43  STA $43FA        ; [$43FA] ← A
$5D80  A9 20     LDA #$20         ; A ← #$20
$5D82  85 77     STA $77          ; [$0077] ← A
$5D84  A9 00     LDA #$00         ; A ← #$00
$5D86  85 76     STA $76          ; [$0076] ← A
$5D88  A2 20     LDX #$20         ; X ← #$20
$5D8A  A8        TAY              ; Y ← A
InitGame_ClearLoop:
$5D8B  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5D8D  C8        INY              ; Y ← Y+1
$5D8E  D0 FB     BNE $5D8B        ; 若 Z=0 则跳转 InitGame_ClearLoop
$5D90  E6 77     INC $77          ; [$0077] ← [$0077]+1
$5D92  CA        DEX              ; X ← X-1
$5D93  D0 F6     BNE $5D8B        ; 若 Z=0 则跳转 InitGame_ClearLoop
$5D95  A2 BF     LDX #$BF         ; X ← #$BF
InitGame_GroundLoop:
$5D97  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$5D9A  85 77     STA $77          ; [$0077] ← A
$5D9C  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5D9F  85 76     STA $76          ; [$0076] ← A
$5DA1  A0 24     LDY #$24         ; Y ← #$24
InitGame_GroundLoop1:
$5DA3  AD 49 56  LDA $5649        ; A ← [ground_color_e $5649]
$5DA6  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5DA8  88        DEY              ; Y ← Y-1
$5DA9  AD 4A 56  LDA $564A        ; A ← [ground_color_o $564A]
$5DAC  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5DAE  88        DEY              ; Y ← Y-1
$5DAF  D0 F2     BNE $5DA3        ; 若 Z=0 则跳转 InitGame_GroundLoop1
$5DB1  CA        DEX              ; X ← X-1
$5DB2  E0 BE     CPX #$BE         ; 比较 X 与 #$BE
$5DB4  F0 E1     BEQ $5D97        ; 若 Z=1 则跳转 InitGame_GroundLoop
$5DB6  A2 BD     LDX #$BD         ; X ← #$BD
InitGame_BoxLoop:
$5DB8  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$5DBB  85 77     STA $77          ; [$0077] ← A
$5DBD  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5DC0  85 76     STA $76          ; [$0076] ← A
$5DC2  A0 10     LDY #$10         ; Y ← #$10
$5DC4  A9 7E     LDA #$7E         ; A ← #$7E
$5DC6  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5DC8  C8        INY              ; Y ← Y+1
$5DC9  A9 7F     LDA #$7F         ; A ← #$7F
InitGame_BoxLoop1:
$5DCB  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5DCD  C8        INY              ; Y ← Y+1
$5DCE  C0 15     CPY #$15         ; 比较 Y 与 #$15
$5DD0  90 F9     BCC $5DCB        ; 若 C=0 则跳转 InitGame_BoxLoop1
$5DD2  A9 3F     LDA #$3F         ; A ← #$3F
$5DD4  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5DD6  CA        DEX              ; X ← X-1
$5DD7  E0 AF     CPX #$AF         ; 比较 X 与 #$AF
$5DD9  B0 DD     BCS $5DB8        ; 若 C=1 则跳转 InitGame_BoxLoop
$5DDB  20 31 6C  JSR $6C31        ; 调用 draw_gun_base
$5DDE  A9 00     LDA #$00         ; A ← #$00
$5DE0  8D EB 42  STA $42EB        ; [cur_score $42EB] ← A
$5DE3  8D EC 42  STA $42EC        ; [$42EC] ← A
$5DE6  4C DC 5B  JMP $5BDC        ; 跳转 DrawScore
$5DE9  00                       .byte $00

; ── $5DEA  fire_shell  [shells] ──
; Allocate a shell, set velocity from gun angle, draw muzzle (hand-written JS).

fire_shell:
$5DEA  AD E8 42  LDA $42E8        ; A ← [gun_destroy_timer $42E8]
$5DED  D0 10     BNE $5DFF        ; 若 Z=0 则跳转 FireShell_Return
$5DEF  A2 00     LDX #$00         ; X ← #$00
FireShell_FindLoop:
$5DF1  BD F5 42  LDA $42F5,X      ; A ← [$42F5+X]
$5DF4  F0 0A     BEQ $5E00        ; 若 Z=1 则跳转 FireShell_FoundSlot
$5DF6  8A        TXA              ; A ← X
$5DF7  18        CLC              ; 清进位 C
$5DF8  69 09     ADC #$09         ; A ← A + #$09 + C
$5DFA  AA        TAX              ; X ← A
$5DFB  E0 48     CPX #$48         ; 比较 X 与 #$48
$5DFD  90 F2     BCC $5DF1        ; 若 C=0 则跳转 FireShell_FindLoop
FireShell_Return:
$5DFF  60        RTS              ; 返回
FireShell_FoundSlot:
$5E00  A9 01     LDA #$01         ; A ← #$01
$5E02  9D F5 42  STA $42F5,X      ; [$42F5+X] ← A
$5E05  A9 00     LDA #$00         ; A ← #$00
$5E07  9D F7 42  STA $42F7,X      ; [shell_x_lo $42F7+X] ← A
$5E0A  9D F9 42  STA $42F9,X      ; [shell_y_lo $42F9+X] ← A
$5E0D  AD EA 42  LDA $42EA        ; A ← [cur_gun_angle $42EA]
$5E10  0A        ASL A            ; A ← 左移一位
$5E11  0A        ASL A            ; A ← 左移一位
$5E12  A8        TAY              ; Y ← A
$5E13  B9 B8 60  LDA $60B8,Y      ; A ← [shell_deltay_lo $60B8+Y]
$5E16  9D FD 42  STA $42FD,X      ; [shell_dy_lo $42FD+X] ← A
$5E19  B9 B9 60  LDA $60B9,Y      ; A ← [shell_deltay_hi $60B9+Y]
$5E1C  9D FC 42  STA $42FC,X      ; [shell_dy_hi $42FC+X] ← A
$5E1F  B9 BA 60  LDA $60BA,Y      ; A ← [shell_deltax_lo $60BA+Y]
$5E22  9D FB 42  STA $42FB,X      ; [shell_dx_lo $42FB+X] ← A
$5E25  B9 BB 60  LDA $60BB,Y      ; A ← [shell_deltax_hi $60BB+Y]
$5E28  9D FA 42  STA $42FA,X      ; [shell_dx_hi $42FA+X] ← A
$5E2B  AC EA 42  LDY $42EA        ; Y ← [cur_gun_angle $42EA]
$5E2E  B9 9D 46  LDA $469D,Y      ; A ← [$469D+Y]
$5E31  A8        TAY              ; Y ← A
$5E32  B9 83 5E  LDA $5E83,Y      ; A ← [$5E83+Y]
$5E35  9D F6 42  STA $42F6,X      ; [shell_x_hi $42F6+X] ← A
$5E38  4D E4 42  EOR $42E4        ; A ← A ^ [rng_state $42E4]
$5E3B  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$5E3E  B9 84 5E  LDA $5E84,Y      ; A ← [$5E84+Y]
$5E41  9D F8 42  STA $42F8,X      ; [shell_y_hi $42F8+X] ← A
$5E44  A8        TAY              ; Y ← A
$5E45  B9 5E 4D  LDA $4D5E,Y      ; A ← [hires_addr_hi $4D5E+Y]
$5E48  85 77     STA $77          ; [$0077] ← A
$5E4A  4D E5 42  EOR $42E5        ; A ← A ^ [$42E5]
$5E4D  8D E5 42  STA $42E5        ; [$42E5] ← A
$5E50  B9 1E 4E  LDA $4E1E,Y      ; A ← [hires_addr_lo $4E1E+Y]
$5E53  85 76     STA $76          ; [$0076] ← A
$5E55  4D E4 42  EOR $42E4        ; A ← A ^ [rng_state $42E4]
$5E58  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$5E5B  BD F6 42  LDA $42F6,X      ; A ← [shell_x_hi $42F6+X]
$5E5E  AA        TAX              ; X ← A
$5E5F  BC DE 4E  LDY $4EDE,X      ; Y ← [xc_to_byte $4EDE+X]
$5E62  BD F6 4F  LDA $4FF6,X      ; A ← [xc_to_pixel $4FF6+X]
$5E65  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$5E67  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5E69  AD D5 6C  LDA $6CD5        ; A ← [sound_event_num $6CD5]
$5E6C  30 04     BMI $5E72        ; 若 N=1 则跳转 FireShell_Neg
$5E6E  C9 01     CMP #$01         ; 比较 A 与 #$01
$5E70  D0 09     BNE $5E7B        ; 若 Z=0 则跳转 FireShell_SubPoint
FireShell_Neg:
$5E72  A2 01     LDX #$01         ; X ← #$01
$5E74  8E D5 6C  STX $6CD5        ; [sound_event_num $6CD5] ← X
$5E77  CA        DEX              ; X ← X-1
$5E78  8E D6 6C  STX $6CD6        ; [sound_event_ctr $6CD6] ← X
FireShell_SubPoint:
$5E7B  A9 01     LDA #$01         ; A ← #$01
$5E7D  A2 00     LDX #$00         ; X ← #$00
$5E7F  20 E6 5B  JSR $5BE6        ; 调用 reduce_score
$5E82  60        RTS              ; 返回
$5E83  8B A6 8B A4 8B A2 8A A1  .byte $8B,$A6,$8B,$A4,$8B,$A2,$8A,$A1
$5E8B  8A 9F 89 9E 86 9D 85 9D  .byte $8A,$9F,$89,$9E,$86,$9D,$85,$9D
$5E93  83 9C 7F 9C 7D 9C 79 9C  .byte $83,$9C,$7F,$9C,$7D,$9C,$79,$9C
$5E9B  75 9C 74 9D 73 9E 71 9F  .byte $75,$9C,$74,$9D,$73,$9E,$71,$9F
$5EA3  70 A0 70 A4 70 A6 7E 9C  .byte $70,$A0,$70,$A4,$70,$A6,$7E,$9C ; "p p$p&~"
$5EAB  00                       .byte $00

; ── $5EAC  update_shells  [shells] ──
; Move shells, test para/bomb/flier collisions, erase old pixels (hand-written JS).

update_shells:
$5EAC  A0 00     LDY #$00         ; Y ← #$00
UpdateShells_ShellLoop:
$5EAE  84 78     STY $78          ; [$0078] ← Y
$5EB0  B9 F5 42  LDA $42F5,Y      ; A ← [$42F5+Y]
$5EB3  D0 15     BNE $5ECA        ; 若 Z=0 则跳转 UpdateShells_EraseShell
$5EB5  A0 08     LDY #$08         ; Y ← #$08
UpdateShells_Loop1:
$5EB7  A2 00     LDX #$00         ; X ← #$00
UpdateShells_Loop2:
$5EB9  E8        INX              ; X ← X+1
$5EBA  CA        DEX              ; X ← X-1
$5EBB  E8        INX              ; X ← X+1
$5EBC  CA        DEX              ; X ← X-1
$5EBD  E8        INX              ; X ← X+1
$5EBE  E0 30     CPX #$30         ; 比较 X 与 #$30
$5EC0  F0 F7     BEQ $5EB9        ; 若 Z=1 则跳转 UpdateShells_Loop2
$5EC2  88        DEY              ; Y ← Y-1
$5EC3  D0 F2     BNE $5EB7        ; 若 Z=0 则跳转 UpdateShells_Loop1
$5EC5  A4 78     LDY $78          ; Y ← [$0078]
$5EC7  4C C2 5F  JMP $5FC2        ; 跳转 UpdateShells_NextShell
UpdateShells_EraseShell:
$5ECA  BE F8 42  LDX $42F8,Y      ; X ← [shell_y_hi $42F8+Y]
$5ECD  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$5ED0  85 77     STA $77          ; [$0077] ← A
$5ED2  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5ED5  85 76     STA $76          ; [$0076] ← A
$5ED7  BE F6 42  LDX $42F6,Y      ; X ← [shell_x_hi $42F6+Y]
$5EDA  BC DE 4E  LDY $4EDE,X      ; Y ← [xc_to_byte $4EDE+X]
$5EDD  BD F6 4F  LDA $4FF6,X      ; A ← [xc_to_pixel $4FF6+X]
$5EE0  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$5EE2  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5EE4  AD AD 60  LDA $60AD        ; A ← [is_steerable $60AD]
$5EE7  D0 19     BNE $5F02        ; 若 Z=0 则跳转 UpdateShells_DoSteering
$5EE9  A6 78     LDX $78          ; X ← [$0078]
$5EEB  BD FA 42  LDA $42FA,X      ; A ← [shell_dx_hi $42FA+X]
$5EEE  85 7A     STA $7A          ; [$007A] ← A
$5EF0  BD FB 42  LDA $42FB,X      ; A ← [shell_dx_lo $42FB+X]
$5EF3  85 79     STA $79          ; [$0079] ← A
$5EF5  BD FC 42  LDA $42FC,X      ; A ← [shell_dy_hi $42FC+X]
$5EF8  85 7C     STA $7C          ; [$007C] ← A
$5EFA  BD FD 42  LDA $42FD,X      ; A ← [shell_dy_lo $42FD+X]
$5EFD  85 7B     STA $7B          ; [$007B] ← A
$5EFF  4C 1C 5F  JMP $5F1C        ; 跳转 UpdateShells_Comm
UpdateShells_DoSteering:
$5F02  AD EA 42  LDA $42EA        ; A ← [cur_gun_angle $42EA]
$5F05  0A        ASL A            ; A ← 左移一位
$5F06  0A        ASL A            ; A ← 左移一位
$5F07  AA        TAX              ; X ← A
$5F08  BD B8 60  LDA $60B8,X      ; A ← [shell_deltay_lo $60B8+X]
$5F0B  85 7B     STA $7B          ; [$007B] ← A
$5F0D  BD B9 60  LDA $60B9,X      ; A ← [shell_deltay_hi $60B9+X]
$5F10  85 7C     STA $7C          ; [$007C] ← A
$5F12  BD BA 60  LDA $60BA,X      ; A ← [shell_deltax_lo $60BA+X]
$5F15  85 79     STA $79          ; [$0079] ← A
$5F17  BD BB 60  LDA $60BB,X      ; A ← [shell_deltax_hi $60BB+X]
$5F1A  85 7A     STA $7A          ; [$007A] ← A
UpdateShells_Comm:
$5F1C  A6 78     LDX $78          ; X ← [$0078]
$5F1E  BD F6 42  LDA $42F6,X      ; A ← [shell_x_hi $42F6+X]
$5F21  85 7D     STA $7D          ; [$007D] ← A
$5F23  BD F7 42  LDA $42F7,X      ; A ← [shell_x_lo $42F7+X]
$5F26  85 7E     STA $7E          ; [$007E] ← A
$5F28  BD F8 42  LDA $42F8,X      ; A ← [shell_y_hi $42F8+X]
$5F2B  85 7F     STA $7F          ; [$007F] ← A
$5F2D  BD F9 42  LDA $42F9,X      ; A ← [shell_y_lo $42F9+X]
$5F30  85 80     STA $80          ; [$0080] ← A
$5F32  AD AD 60  LDA $60AD        ; A ← [is_steerable $60AD]
$5F35  49 01     EOR #$01         ; A ← A ^ #$01
$5F37  0A        ASL A            ; A ← 左移一位
$5F38  0A        ASL A            ; A ← 左移一位
$5F39  69 08     ADC #$08         ; A ← A + #$08 + C
$5F3B  85 84     STA $84          ; [$0084] ← A
UpdateShells_MoveLoop:
$5F3D  A5 7E     LDA $7E          ; A ← [$007E]
$5F3F  18        CLC              ; 清进位 C
$5F40  65 79     ADC $79          ; A ← A + [$0079] + C
$5F42  85 7E     STA $7E          ; [$007E] ← A
$5F44  A5 7D     LDA $7D          ; A ← [$007D]
$5F46  65 7A     ADC $7A          ; A ← A + [$007A] + C
$5F48  85 7D     STA $7D          ; [$007D] ← A
$5F4A  F0 6F     BEQ $5FBB        ; 若 Z=1 则跳转 UpdateShells_DisableShell
$5F4C  A5 80     LDA $80          ; A ← [$0080]
$5F4E  38        SEC              ; 置进位 C
$5F4F  E5 7B     SBC $7B          ; A ← A - [$007B] - (1-C)
$5F51  85 80     STA $80          ; [$0080] ← A
$5F53  A5 7F     LDA $7F          ; A ← [$007F]
$5F55  E5 7C     SBC $7C          ; A ← A - [$007C] - (1-C)
$5F57  85 7F     STA $7F          ; [$007F] ← A
$5F59  C9 BE     CMP #$BE         ; 比较 A 与 #$BE
$5F5B  B0 5E     BCS $5FBB        ; 若 C=1 则跳转 UpdateShells_DisableShell
$5F5D  AA        TAX              ; X ← A
$5F5E  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$5F61  85 77     STA $77          ; [$0077] ← A
$5F63  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$5F66  85 76     STA $76          ; [$0076] ← A
$5F68  A6 7D     LDX $7D          ; X ← [$007D]
$5F6A  BC DE 4E  LDY $4EDE,X      ; Y ← [xc_to_byte $4EDE+X]
$5F6D  BD F6 4F  LDA $4FF6,X      ; A ← [xc_to_pixel $4FF6+X]
$5F70  31 76     AND ($76),Y      ; A ← A & [($76)+Y]
$5F72  F0 23     BEQ $5F97        ; 若 Z=1 则跳转 UpdateShells_NoColl
$5F74  86 85     STX $85          ; [$0085] ← X
$5F76  84 86     STY $86          ; [$0086] ← Y
$5F78  A6 78     LDX $78          ; X ← [$0078]
$5F7A  20 18 60  JSR $6018        ; 调用 test_para_shot
$5F7D  90 3C     BCC $5FBB        ; 若 C=0 则跳转 UpdateShells_DisableShell
$5F7F  20 CF 5F  JSR $5FCF        ; 调用 test_bomb_shot
$5F82  90 37     BCC $5FBB        ; 若 C=0 则跳转 UpdateShells_DisableShell
$5F84  A4 7D     LDY $7D          ; Y ← [$007D]
$5F86  BE DE 4E  LDX $4EDE,Y      ; X ← [xc_to_byte $4EDE+Y]
$5F89  B9 F6 4F  LDA $4FF6,Y      ; A ← [xc_to_pixel $4FF6+Y]
$5F8C  A4 7F     LDY $7F          ; Y ← [$007F]
$5F8E  20 8A 68  JSR $688A        ; 调用 test_flier_shot
$5F91  90 28     BCC $5FBB        ; 若 C=0 则跳转 UpdateShells_DisableShell
$5F93  A6 85     LDX $85          ; X ← [$0085]
$5F95  A4 86     LDY $86          ; Y ← [$0086]
UpdateShells_NoColl:
$5F97  C6 84     DEC $84          ; [$0084] ← [$0084]-1
$5F99  D0 A2     BNE $5F3D        ; 若 Z=0 则跳转 UpdateShells_MoveLoop
$5F9B  BD F6 4F  LDA $4FF6,X      ; A ← [xc_to_pixel $4FF6+X]
$5F9E  51 76     EOR ($76),Y      ; A ← A ^ [($76)+Y]
$5FA0  91 76     STA ($76),Y      ; [($76)+Y] ← A
$5FA2  A4 78     LDY $78          ; Y ← [$0078]
$5FA4  A5 7D     LDA $7D          ; A ← [$007D]
$5FA6  99 F6 42  STA $42F6,Y      ; [shell_x_hi $42F6+Y] ← A
$5FA9  A5 7E     LDA $7E          ; A ← [$007E]
$5FAB  99 F7 42  STA $42F7,Y      ; [shell_x_lo $42F7+Y] ← A
$5FAE  A5 7F     LDA $7F          ; A ← [$007F]
$5FB0  99 F8 42  STA $42F8,Y      ; [shell_y_hi $42F8+Y] ← A
$5FB3  A5 80     LDA $80          ; A ← [$0080]
$5FB5  99 F9 42  STA $42F9,Y      ; [shell_y_lo $42F9+Y] ← A
$5FB8  4C C2 5F  JMP $5FC2        ; 跳转 UpdateShells_NextShell
UpdateShells_DisableShell:
$5FBB  A4 78     LDY $78          ; Y ← [$0078]
$5FBD  A9 00     LDA #$00         ; A ← #$00
$5FBF  99 F5 42  STA $42F5,Y      ; [$42F5+Y] ← A
UpdateShells_NextShell:
$5FC2  98        TYA              ; A ← Y
$5FC3  18        CLC              ; 清进位 C
$5FC4  69 09     ADC #$09         ; A ← A + #$09 + C
$5FC6  A8        TAY              ; Y ← A
$5FC7  C0 48     CPY #$48         ; 比较 Y 与 #$48
$5FC9  B0 03     BCS $5FCE        ; 若 C=1 则跳转 UpdateShells_Return
$5FCB  4C AE 5E  JMP $5EAE        ; 跳转 UpdateShells_ShellLoop
UpdateShells_Return:
$5FCE  60        RTS              ; 返回

; ── $5FCF  test_bomb_shot  [shells] ──
; Test shell against the two falling bombs (hand-written JS).

test_bomb_shot:
$5FCF  A2 00     LDX #$00         ; X ← #$00
TestBombShot_Loop:
$5FD1  BD 49 6B  LDA $6B49,X      ; A ← [bomb_old_status $6B49+X]
$5FD4  1D 51 6B  ORA $6B51,X      ; A ← A | [bomb_status $6B51+X]
$5FD7  F0 2F     BEQ $6008        ; 若 Z=1 则跳转 TestBombShot_Next
$5FD9  A5 7F     LDA $7F          ; A ← [$007F]
$5FDB  38        SEC              ; 置进位 C
$5FDC  FD 4F 6B  SBC $6B4F,X      ; A ← A - [bomb_old_y $6B4F+X] - (1-C)
$5FDF  C9 04     CMP #$04         ; 比较 A 与 #$04
$5FE1  B0 25     BCS $6008        ; 若 C=1 则跳转 TestBombShot_Next
$5FE3  0A        ASL A            ; A ← 左移一位
$5FE4  85 74     STA $74          ; [$0074] ← A
$5FE6  A4 7D     LDY $7D          ; Y ← [$007D]
$5FE8  B9 F6 4F  LDA $4FF6,Y      ; A ← [xc_to_pixel $4FF6+Y]
$5FEB  85 87     STA $87          ; [$0087] ← A
$5FED  B9 DE 4E  LDA $4EDE,Y      ; A ← [xc_to_byte $4EDE+Y]
$5FF0  38        SEC              ; 置进位 C
$5FF1  FD 4D 6B  SBC $6B4D,X      ; A ← A - [bomb_old_x_hi $6B4D+X] - (1-C)
$5FF4  C9 02     CMP #$02         ; 比较 A 与 #$02
$5FF6  B0 10     BCS $6008        ; 若 C=1 则跳转 TestBombShot_Next
$5FF8  65 74     ADC $74          ; A ← A + [$0074] + C
$5FFA  BC 4B 6B  LDY $6B4B,X      ; Y ← [bomb_old_x_lo $6B4B+X]
$5FFD  79 C7 6B  ADC $6BC7,Y      ; A ← A + [bomb_offsets $6BC7+Y] + C
$6000  A8        TAY              ; Y ← A
$6001  B9 CE 6B  LDA $6BCE,Y      ; A ← [bomb_images $6BCE+Y]
$6004  25 87     AND $87          ; A ← A & [$0087]
$6006  D0 06     BNE $600E        ; 若 Z=0 则跳转 TestBombShot_Clash
TestBombShot_Next:
$6008  E8        INX              ; X ← X+1
$6009  E0 02     CPX #$02         ; 比较 X 与 #$02
$600B  90 C4     BCC $5FD1        ; 若 C=0 则跳转 TestBombShot_Loop
$600D  60        RTS              ; 返回
TestBombShot_Clash:
$600E  A9 00     LDA #$00         ; A ← #$00
$6010  9D 51 6B  STA $6B51,X      ; [bomb_status $6B51+X] ← A
$6013  20 1D 6B  JSR $6B1D        ; 调用 bomb_shot_fx
$6016  18        CLC              ; 清进位 C
$6017  60        RTS              ; 返回

; ── $6018  test_para_shot  [shells] ──
; Test shell against para body masks and award score (hand-written JS).

test_para_shot:
$6018  A6 7D     LDX $7D          ; X ← [$007D]
$601A  BD DE 4E  LDA $4EDE,X      ; A ← [xc_to_byte $4EDE+X]
$601D  85 81     STA $81          ; [$0081] ← A
$601F  A2 00     LDX #$00         ; X ← #$00
TestParaShot_Loop:
$6021  BD 6E 43  LDA $436E,X      ; A ← [para_old_status $436E+X]
$6024  F0 29     BEQ $604F        ; 若 Z=1 则跳转 TestParaShot_Next
$6026  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$6029  C5 81     CMP $81          ; 比较 A 与 [$0081]
$602B  D0 22     BNE $604F        ; 若 Z=0 则跳转 TestParaShot_Next
$602D  A5 7F     LDA $7F          ; A ← [$007F]
$602F  38        SEC              ; 置进位 C
$6030  FD 71 43  SBC $4371,X      ; A ← A - [para_old_ypos $4371+X] - (1-C)
$6033  30 1A     BMI $604F        ; 若 N=1 则跳转 TestParaShot_Next
$6035  C9 0A     CMP #$0A         ; 比较 A 与 #$0A
$6037  B0 16     BCS $604F        ; 若 C=1 则跳转 TestParaShot_Next
$6039  A8        TAY              ; Y ← A
$603A  BD 6E 43  LDA $436E,X      ; A ← [para_old_status $436E+X]
$603D  10 04     BPL $6043        ; 若 N=0 则跳转 TestParaShot_WithChute
$603F  C0 04     CPY #$04         ; 比较 Y 与 #$04
$6041  90 0C     BCC $604F        ; 若 C=0 则跳转 TestParaShot_Next
TestParaShot_WithChute:
$6043  84 83     STY $83          ; [$0083] ← Y
$6045  B9 AE 60  LDA $60AE,Y      ; A ← [para_img $60AE+Y]
$6048  A4 7D     LDY $7D          ; Y ← [$007D]
$604A  39 F6 4F  AND $4FF6,Y      ; A ← A & [xc_to_pixel $4FF6+Y]
$604D  D0 0A     BNE $6059        ; 若 Z=0 则跳转 TestParaShot_Clash
TestParaShot_Next:
$604F  8A        TXA              ; A ← X
$6050  18        CLC              ; 清进位 C
$6051  69 05     ADC #$05         ; A ← A + #$05 + C
$6053  AA        TAX              ; X ← A
$6054  C9 28     CMP #$28         ; 比较 A 与 #$28
$6056  90 C9     BCC $6021        ; 若 C=0 则跳转 TestParaShot_Loop
$6058  60        RTS              ; 返回
TestParaShot_Clash:
$6059  86 82     STX $82          ; [$0082] ← X
$605B  A9 00     LDA #$00         ; A ← #$00
$605D  A4 83     LDY $83          ; Y ← [$0083]
$605F  C0 04     CPY #$04         ; 比较 Y 与 #$04
$6061  B0 02     BCS $6065        ; 若 C=1 则跳转 TestParaShot_HitBody
$6063  A9 01     LDA #$01         ; A ← #$01
TestParaShot_HitBody:
$6065  48        PHA              ; 压栈 A
$6066  C9 00     CMP #$00         ; 比较 A 与 #$00
$6068  F0 04     BEQ $606E        ; 若 Z=1 则跳转 TestParaShot_HitBody1_606E
$606A  A9 03     LDA #$03         ; A ← #$03
$606C  D0 02     BNE $6070        ; 若 Z=0 则跳转 TestParaShot_SetSound
TestParaShot_HitBody1_606E:
$606E  A9 04     LDA #$04         ; A ← #$04
TestParaShot_SetSound:
$6070  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
$6073  A9 00     LDA #$00         ; A ← #$00
$6075  8D D6 6C  STA $6CD6        ; [sound_event_ctr $6CD6] ← A
$6078  BD 6F 43  LDA $436F,X      ; A ← [para_xpos $436F+X]
$607B  48        PHA              ; 压栈 A
$607C  A9 00     LDA #$00         ; A ← #$00
$607E  48        PHA              ; 压栈 A
$607F  BD 71 43  LDA $4371,X      ; A ← [para_old_ypos $4371+X]
$6082  48        PHA              ; 压栈 A
$6083  A9 00     LDA #$00         ; A ← #$00
$6085  48        PHA              ; 压栈 A
$6086  A9 02     LDA #$02         ; A ← #$02
$6088  48        PHA              ; 压栈 A
$6089  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$608C  A6 82     LDX $82          ; X ← [$0082]
$608E  A5 83     LDA $83          ; A ← [$0083]
$6090  C9 04     CMP #$04         ; 比较 A 与 #$04
$6092  B0 07     BCS $609B        ; 若 C=1 则跳转 TestParaShot_HitBody1_609B
$6094  A9 FF     LDA #$FF         ; A ← #$FF
$6096  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
$6099  18        CLC              ; 清进位 C
$609A  60        RTS              ; 返回
TestParaShot_HitBody1_609B:
$609B  A9 00     LDA #$00         ; A ← #$00
$609D  9D 6D 43  STA $436D,X      ; [para_status $436D+X] ← A
$60A0  86 83     STX $83          ; [$0083] ← X
$60A2  A9 02     LDA #$02         ; A ← #$02
$60A4  A2 00     LDX #$00         ; X ← #$00
$60A6  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$60A9  A6 83     LDX $83          ; X ← [$0083]
$60AB  18        CLC              ; 清进位 C
$60AC  60        RTS              ; 返回

is_steerable:
$60AD  00                       .byte $00 ; 可操控标志

para_img:
$60AE  1C 3E 7F 41 2A 3E 5D 1C  .byte $1C,$3E,$7F,$41,$2A,$3E,$5D,$1C ; 伞兵图像缓冲  "A*>]"
$60B6  14 22                    .byte $14,$22

shell_deltay_lo:
$60B8  00                       .byte $00 ; 炮弹 Y 速度低字节表

shell_deltay_hi:
$60B9  00                       .byte $00 ; 炮弹 Y 速度高字节表

shell_deltax_lo:
$60BA  00                       .byte $00 ; 炮弹 X 速度低字节表

shell_deltax_hi:
$60BB  00 00 00 00 01 0F 00 00  .byte $00,$00,$00,$00,$01,$0F,$00,$00 ; 炮弹 X 速度高字节表
$60C3  01 1E 00 FE 00 2C 00 FC  .byte $01,$1E,$00,$FE,$00,$2C,$00,$FC
$60CB  00 3B 00 F9 00 49 00 F5  .byte $00,$3B,$00,$F9,$00,$49,$00,$F5
$60D3  00 58 00 F1 00 65 00 EB  .byte $00,$58,$00,$F1,$00,$65,$00,$EB
$60DB  00 73 00 E5 00 80 00 DE  .byte $00,$73,$00,$E5,$00,$80,$00,$DE
$60E3  00 8D 00 D6 00 99 00 CD  .byte $00,$8D,$00,$D6,$00,$99,$00,$CD
$60EB  00 A5 00 C4 00 B0 00 BA  .byte $00,$A5,$00,$C4,$00,$B0,$00,$BA
$60F3  00 BA 00 B0 00 C4 00 A5  .byte $00,$BA,$00,$B0,$00,$C4,$00,$A5
$60FB  00 CD 00 99 00 D6 00 8D  .byte $00,$CD,$00,$99,$00,$D6,$00,$8D
$6103  00 DE 00 80 00 E5 00 73  .byte $00,$DE,$00,$80,$00,$E5,$00,$73
$610B  00 EB 00 65 00 F1 00 58  .byte $00,$EB,$00,$65,$00,$F1,$00,$58
$6113  00 F5 00 49 00 F9 00 3B  .byte $00,$F5,$00,$49,$00,$F9,$00,$3B
$611B  00 FC 00 2C 00 FE 00 1E  .byte $00,$FC,$00,$2C,$00,$FE,$00,$1E
$6123  00 00 01 0F 00 00 01 00  .byte $00,$00,$01,$0F,$00,$00,$01,$00
$612B  00 00 01 F1 FF FE 00 E2  .byte $00,$00,$01,$F1,$FF,$FE,$00,$E2
$6133  FF FC 00 D4 FF F9 00 C5  .byte $FF,$FC,$00,$D4,$FF,$F9,$00,$C5
$613B  FF F5 00 B7 FF F1 00 A8  .byte $FF,$F5,$00,$B7,$FF,$F1,$00,$A8
$6143  FF EB 00 9B FF E5 00 8D  .byte $FF,$EB,$00,$9B,$FF,$E5,$00,$8D
$614B  FF DE 00 80 FF D6 00 73  .byte $FF,$DE,$00,$80,$FF,$D6,$00,$73
$6153  FF CD 00 67 FF C4 00 5C  .byte $FF,$CD,$00,$67,$FF,$C4,$00,$5C
$615B  FF BA 00 50 FF B0 00 46  .byte $FF,$BA,$00,$50,$FF,$B0,$00,$46
$6163  FF A5 00 3C FF 99 00 33  .byte $FF,$A5,$00,$3C,$FF,$99,$00,$33
$616B  FF 8D 00 2A FF 80 00 22  .byte $FF,$8D,$00,$2A,$FF,$80,$00,$22
$6173  FF 73 00 1B FF 65 00 15  .byte $FF,$73,$00,$1B,$FF,$65,$00,$15
$617B  FF 58 00 0F FF 49 00 0B  .byte $FF,$58,$00,$0F,$FF,$49,$00,$0B
$6183  FF 3B 00 07 FF 2C 00 04  .byte $FF,$3B,$00,$07,$FF,$2C,$00,$04
$618B  FF 1E 00 02 FF 0F 00 00  .byte $FF,$1E,$00,$02,$FF,$0F,$00,$00
$6193  FF 00 00 00 FF 00 FF     .byte $FF,$00,$00,$00,$FF,$00,$FF

; ── $619A  try_create_flier  [flier] ──
; Spawn a helicopter/bomber in a free flier slot (hand-written JS).

try_create_flier:
$619A  AD 28 5B  LDA $5B28        ; A ← [sabotage_side $5B28]
$619D  0D D9 42  ORA $42D9        ; A ← A | [delay_ctr $42D9]
$61A0  F0 01     BEQ $61A3        ; 若 Z=1 则跳转 TryCreateFlier_CheckThing?
$61A2  60        RTS              ; 返回
TryCreateFlier_CheckThing?:
$61A3  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$61A6  18        CLC              ; 清进位 C
$61A7  69 43     ADC #$43         ; A ← A + #$43 + C
$61A9  8D E4 42  STA $42E4        ; [rng_state $42E4] ← A
$61AC  90 03     BCC $61B1        ; 若 C=0 则跳转 TryCreateFlier_NoInc
$61AE  EE E5 42  INC $42E5        ; [$42E5] ← [$42E5]+1
TryCreateFlier_NoInc:
$61B1  CD EE 42  CMP $42EE        ; 比较 A 与 [flier_create_threshold $42EE]
$61B4  B0 13     BCS $61C9        ; 若 C=1 则跳转 TryCreateFlier_Return
$61B6  A2 00     LDX #$00         ; X ← #$00
TryCreateFlier_Loop_61B8:
$61B8  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$61BB  1D 49 43  ORA $4349,X      ; A ← A | [flier_status $4349+X]
$61BE  F0 0A     BEQ $61CA        ; 若 Z=1 则跳转 TryCreateFlier_EmptySlot
$61C0  8A        TXA              ; A ← X
$61C1  18        CLC              ; 清进位 C
$61C2  69 0A     ADC #$0A         ; A ← A + #$0A + C
$61C4  AA        TAX              ; X ← A
$61C5  E0 28     CPX #$28         ; 比较 X 与 #$28
$61C7  90 EF     BCC $61B8        ; 若 C=0 则跳转 TryCreateFlier_Loop_61B8
TryCreateFlier_Return:
$61C9  60        RTS              ; 返回
TryCreateFlier_EmptySlot:
$61CA  86 78     STX $78          ; [$0078] ← X
$61CC  AC EF 42  LDY $42EF        ; Y ← [wave_counter $42EF]
$61CF  C8        INY              ; Y ← Y+1
$61D0  84 75     STY $75          ; [$0075] ← Y
$61D2  A9 00     LDA #$00         ; A ← #$00
$61D4  85 74     STA $74          ; [$0074] ← A
$61D6  AD E5 42  LDA $42E5        ; A ← [$42E5]
$61D9  A2 08     LDX #$08         ; X ← #$08
TryCreateFlier_Loop_61DB:
$61DB  66 75     ROR $75          ; [$0075] ← 循环右移一位
$61DD  66 74     ROR $74          ; [$0074] ← 循环右移一位
$61DF  A8        TAY              ; Y ← A
$61E0  38        SEC              ; 置进位 C
$61E1  E5 74     SBC $74          ; A ← A - [$0074] - (1-C)
$61E3  B0 01     BCS $61E6        ; 若 C=1 则跳转 TryCreateFlier_Gte
$61E5  98        TYA              ; A ← Y
TryCreateFlier_Gte:
$61E6  CA        DEX              ; X ← X-1
$61E7  D0 F2     BNE $61DB        ; 若 Z=0 则跳转 TryCreateFlier_Loop_61DB
$61E9  85 77     STA $77          ; [$0077] ← A
$61EB  AD E4 42  LDA $42E4        ; A ← [rng_state $42E4]
$61EE  29 01     AND #$01         ; A ← A & #$01
$61F0  85 76     STA $76          ; [$0076] ← A
$61F2  AD EF 42  LDA $42EF        ; A ← [wave_counter $42EF]
$61F5  85 79     STA $79          ; [$0079] ← A
TryCreateFlier_Loop_61F7:
$61F7  A2 00     LDX #$00         ; X ← #$00
TryCreateFlier_Loop1:
$61F9  BD 49 43  LDA $4349,X      ; A ← [flier_status $4349+X]
$61FC  F0 1C     BEQ $621A        ; 若 Z=1 则跳转 TryCreateFlier_Next
$61FE  A4 77     LDY $77          ; Y ← [$0077]
$6200  B9 77 62  LDA $6277,Y      ; A ← [flier_rows $6277+Y]
$6203  38        SEC              ; 置进位 C
$6204  FD 4A 43  SBC $434A,X      ; A ← A - [flier_y $434A+X] - (1-C)
$6207  C9 0B     CMP #$0B         ; 比较 A 与 #$0B
$6209  90 04     BCC $620F        ; 若 C=0 则跳转 TryCreateFlier_SameRow
$620B  C9 F5     CMP #$F5         ; 比较 A 与 #$F5
$620D  90 0B     BCC $621A        ; 若 C=0 则跳转 TryCreateFlier_Next
TryCreateFlier_SameRow:
$620F  BD 49 43  LDA $4349,X      ; A ← [flier_status $4349+X]
$6212  A8        TAY              ; Y ← A
$6213  B9 81 62  LDA $6281,Y      ; A ← [$6281+Y]
$6216  C5 76     CMP $76          ; 比较 A 与 [$0076]
$6218  D0 46     BNE $6260        ; 若 Z=0 则跳转 TryCreateFlier_NextLane
TryCreateFlier_Next:
$621A  8A        TXA              ; A ← X
$621B  18        CLC              ; 清进位 C
$621C  69 0A     ADC #$0A         ; A ← A + #$0A + C
$621E  AA        TAX              ; X ← A
$621F  E0 28     CPX #$28         ; 比较 X 与 #$28
$6221  90 D6     BCC $61F9        ; 若 C=0 则跳转 TryCreateFlier_Loop1
$6223  A6 78     LDX $78          ; X ← [$0078]
$6225  A4 77     LDY $77          ; Y ← [$0077]
$6227  B9 77 62  LDA $6277,Y      ; A ← [flier_rows $6277+Y]
$622A  9D 4A 43  STA $434A,X      ; [flier_y $434A+X] ← A
$622D  A4 76     LDY $76          ; Y ← [$0076]
$622F  F0 0F     BEQ $6240        ; 若 Z=1 则跳转 TryCreateFlier_FlyRight
$6231  A9 26     LDA #$26         ; A ← #$26
$6233  9D 4B 43  STA $434B,X      ; [flier_x_hi $434B+X] ← A
$6236  A9 FD     LDA #$FD         ; A ← #$FD
$6238  9D 4D 43  STA $434D,X      ; [flier_x_vel $434D+X] ← A
$623B  A9 04     LDA #$04         ; A ← #$04
$623D  4C 4C 62  JMP $624C        ; 跳转 TryCreateFlier_Comm
TryCreateFlier_FlyRight:
$6240  A9 FE     LDA #$FE         ; A ← #$FE
$6242  9D 4B 43  STA $434B,X      ; [flier_x_hi $434B+X] ← A
$6245  A9 03     LDA #$03         ; A ← #$03
$6247  9D 4D 43  STA $434D,X      ; [flier_x_vel $434D+X] ← A
$624A  A9 02     LDA #$02         ; A ← #$02
TryCreateFlier_Comm:
$624C  AC DA 42  LDY $42DA        ; Y ← [$42DA]
$624F  F0 03     BEQ $6254        ; 若 Z=1 则跳转 TryCreateFlier_Comm1
$6251  18        CLC              ; 清进位 C
$6252  69 04     ADC #$04         ; A ← A + #$04 + C
TryCreateFlier_Comm1:
$6254  9D 49 43  STA $4349,X      ; [flier_status $4349+X] ← A
$6257  A9 00     LDA #$00         ; A ← #$00
$6259  9D 4E 43  STA $434E,X      ; [flier_y_vel $434E+X] ← A
$625C  9D 4C 43  STA $434C,X      ; [flier_x_lo $434C+X] ← A
$625F  60        RTS              ; 返回
TryCreateFlier_NextLane:
$6260  E6 77     INC $77          ; [$0077] ← [$0077]+1
$6262  A5 77     LDA $77          ; A ← [$0077]
$6264  CD EF 42  CMP $42EF        ; 比较 A 与 [wave_counter $42EF]
$6267  90 06     BCC $626F        ; 若 C=0 则跳转 TryCreateFlier_PickLane
$6269  F0 04     BEQ $626F        ; 若 Z=1 则跳转 TryCreateFlier_PickLane
$626B  A9 00     LDA #$00         ; A ← #$00
$626D  85 77     STA $77          ; [$0077] ← A
TryCreateFlier_PickLane:
$626F  C6 79     DEC $79          ; [$0079] ← [$0079]-1
$6271  F0 03     BEQ $6276        ; 若 Z=1 则跳转 TryCreateFlier_GiveUp
$6273  4C F7 61  JMP $61F7        ; 跳转 TryCreateFlier_Loop_61F7
TryCreateFlier_GiveUp:
$6276  60        RTS              ; 返回

flier_rows:
$6277  04 12 20 2E 3C 4A 58 66  .byte $04,$12,$20,$2E,$3C,$4A,$58,$66 ; flier_rows  " .<JXf"
$627F  74 82 01 01 00 01 01 01  .byte $74,$82,$01,$01,$00,$01,$01,$01
$6287  00 01 01                 .byte $00,$01,$01

; ── $628A  update_fliers  [flier] ──
; Move fliers, update bomber counters, emit heli sound (hand-written JS).

update_fliers:
$628A  A2 00     LDX #$00         ; X ← #$00
$628C  8E 29 64  STX $6429        ; [$6429] ← X
$628F  8E D5 42  STX $42D5        ; [$42D5] ← X
UpdateFliers_Loop_6292:
$6292  86 7D     STX $7D          ; [$007D] ← X
$6294  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$6297  85 79     STA $79          ; [$0079] ← A
$6299  A8        TAY              ; Y ← A
$629A  B9 1F 64  LDA $641F,Y      ; A ← [flier_addrs $641F+Y]
$629D  85 76     STA $76          ; [$0076] ← A
$629F  B9 20 64  LDA $6420,Y      ; A ← [$6420+Y]
$62A2  85 77     STA $77          ; [$0077] ← A
$62A4  BD 49 43  LDA $4349,X      ; A ← [flier_status $4349+X]
$62A7  9D 45 43  STA $4345,X      ; [$4345+X] ← A
$62AA  85 7A     STA $7A          ; [$007A] ← A
$62AC  F0 0C     BEQ $62BA        ; 若 Z=1 则跳转 UpdateFliers_NowInactive
$62AE  C9 06     CMP #$06         ; 比较 A 与 #$06
$62B0  B0 05     BCS $62B7        ; 若 C=1 则跳转 UpdateFliers_IsBomber
$62B2  EE 29 64  INC $6429        ; [$6429] ← [$6429]+1
$62B5  90 03     BCC $62BA        ; 若 C=0 则跳转 UpdateFliers_NowInactive
UpdateFliers_IsBomber:
$62B7  EE D5 42  INC $42D5        ; [$42D5] ← [$42D5]+1
UpdateFliers_NowInactive:
$62BA  A8        TAY              ; Y ← A
$62BB  B9 1F 64  LDA $641F,Y      ; A ← [flier_addrs $641F+Y]
$62BE  85 7B     STA $7B          ; [$007B] ← A
$62C0  B9 20 64  LDA $6420,Y      ; A ← [$6420+Y]
$62C3  85 7C     STA $7C          ; [$007C] ← A
$62C5  BC 48 43  LDY $4348,X      ; Y ← [flier_old_x_lo $4348+X]
$62C8  B9 18 64  LDA $6418,Y      ; A ← [flier_bmp_off $6418+Y]
$62CB  18        CLC              ; 清进位 C
$62CC  65 76     ADC $76          ; A ← A + [$0076] + C
$62CE  85 76     STA $76          ; [$0076] ← A
$62D0  90 02     BCC $62D4        ; 若 C=0 则跳转 UpdateFliers_NoInc_62D4
$62D2  E6 77     INC $77          ; [$0077] ← [$0077]+1
UpdateFliers_NoInc_62D4:
$62D4  BC 4C 43  LDY $434C,X      ; Y ← [flier_x_lo $434C+X]
$62D7  98        TYA              ; A ← Y
$62D8  9D 48 43  STA $4348,X      ; [flier_old_x_lo $4348+X] ← A
$62DB  B9 18 64  LDA $6418,Y      ; A ← [flier_bmp_off $6418+Y]
$62DE  18        CLC              ; 清进位 C
$62DF  65 7B     ADC $7B          ; A ← A + [$007B] + C
$62E1  85 7B     STA $7B          ; [$007B] ← A
$62E3  90 02     BCC $62E7        ; 若 C=0 则跳转 UpdateFliers_NoInc_62E7
$62E5  E6 7C     INC $7C          ; [$007C] ← [$007C]+1
UpdateFliers_NoInc_62E7:
$62E7  BD 46 43  LDA $4346,X      ; A ← [flier_old_y $4346+X]
$62EA  85 7E     STA $7E          ; [$007E] ← A
$62EC  BD 4A 43  LDA $434A,X      ; A ← [flier_y $434A+X]
$62EF  9D 46 43  STA $4346,X      ; [flier_old_y $4346+X] ← A
$62F2  85 7F     STA $7F          ; [$007F] ← A
$62F4  BD 47 43  LDA $4347,X      ; A ← [flier_old_x_hi $4347+X]
$62F7  85 80     STA $80          ; [$0080] ← A
$62F9  BD 4B 43  LDA $434B,X      ; A ← [flier_x_hi $434B+X]
$62FC  9D 47 43  STA $4347,X      ; [flier_old_x_hi $4347+X] ← A
$62FF  85 81     STA $81          ; [$0081] ← A
$6301  20 68 63  JSR $6368        ; 调用 erase_draw_flier
$6304  A6 7D     LDX $7D          ; X ← [$007D]
$6306  18        CLC              ; 清进位 C
$6307  BD 4D 43  LDA $434D,X      ; A ← [flier_x_vel $434D+X]
$630A  30 0F     BMI $631B        ; 若 N=1 则跳转 UpdateFliers_Leftward
$630C  7D 4C 43  ADC $434C,X      ; A ← A + [flier_x_lo $434C+X] + C
$630F  C9 07     CMP #$07         ; 比较 A 与 #$07
$6311  90 13     BCC $6326        ; 若 C=0 则跳转 UpdateFliers_Comm
$6313  FE 4B 43  INC $434B,X      ; [flier_x_hi $434B+X] ← [flier_x_hi $434B+X]+1
$6316  E9 07     SBC #$07         ; A ← A - #$07 - (1-C)
$6318  4C 26 63  JMP $6326        ; 跳转 UpdateFliers_Comm
UpdateFliers_Leftward:
$631B  7D 4C 43  ADC $434C,X      ; A ← A + [flier_x_lo $434C+X] + C
$631E  10 06     BPL $6326        ; 若 N=0 则跳转 UpdateFliers_Comm
$6320  DE 4B 43  DEC $434B,X      ; [flier_x_hi $434B+X] ← [flier_x_hi $434B+X]-1
$6323  18        CLC              ; 清进位 C
$6324  69 07     ADC #$07         ; A ← A + #$07 + C
UpdateFliers_Comm:
$6326  9D 4C 43  STA $434C,X      ; [flier_x_lo $434C+X] ← A
$6329  BD 4B 43  LDA $434B,X      ; A ← [flier_x_hi $434B+X]
$632C  C9 2B     CMP #$2B         ; 比较 A 与 #$2B
$632E  90 09     BCC $6339        ; 若 C=0 则跳转 UpdateFliers_UpdateY
$6330  C9 FD     CMP #$FD         ; 比较 A 与 #$FD
$6332  B0 05     BCS $6339        ; 若 C=1 则跳转 UpdateFliers_UpdateY
$6334  A9 00     LDA #$00         ; A ← #$00
$6336  9D 49 43  STA $4349,X      ; [flier_status $4349+X] ← A
UpdateFliers_UpdateY:
$6339  BD 4A 43  LDA $434A,X      ; A ← [flier_y $434A+X]
$633C  18        CLC              ; 清进位 C
$633D  7D 4E 43  ADC $434E,X      ; A ← A + [flier_y_vel $434E+X] + C
$6340  9D 4A 43  STA $434A,X      ; [flier_y $434A+X] ← A
$6343  8A        TXA              ; A ← X
$6344  18        CLC              ; 清进位 C
$6345  69 0A     ADC #$0A         ; A ← A + #$0A + C
$6347  AA        TAX              ; X ← A
$6348  C9 28     CMP #$28         ; 比较 A 与 #$28
$634A  B0 03     BCS $634F        ; 若 C=1 则跳转 UpdateFliers_HeliSound
$634C  4C 92 62  JMP $6292        ; 跳转 UpdateFliers_Loop_6292
UpdateFliers_HeliSound:
$634F  AD 29 64  LDA $6429        ; A ← [$6429]
$6352  0A        ASL A            ; A ← 左移一位
$6353  0A        ASL A            ; A ← 左移一位
$6354  8D 29 64  STA $6429        ; [$6429] ← A
$6357  F0 0E     BEQ $6367        ; 若 Z=1 则跳转 UpdateFliers_Return
$6359  A9 23     LDA #$23         ; A ← #$23
$635B  38        SEC              ; 置进位 C
$635C  ED 29 64  SBC $6429        ; A ← A - [$6429] - (1-C)
$635F  A8        TAY              ; Y ← A
UpdateFliers_Loop_6360:
$6360  2C 30 C0  BIT $C030        ; 测试 A & [$C030]  [SPKR 扬声器翻转]
$6363  EA        NOP              ; 空操作
$6364  88        DEY              ; Y ← Y-1
$6365  D0 F9     BNE $6360        ; 若 Z=0 则跳转 UpdateFliers_Loop_6360
UpdateFliers_Return:
$6367  60        RTS              ; 返回

; ── $6368  erase_draw_flier  [flier] ──
; XOR-erase old flier bitmap and draw the new one (hand-written JS).

erase_draw_flier:
$6368  A0 00     LDY #$00         ; Y ← #$00
EraseDrawFlier_DrawLoop:
$636A  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$636C  85 85     STA $85          ; [$0085] ← A
$636E  B1 7B     LDA ($7B),Y      ; A ← [($7B)+Y]
$6370  85 89     STA $89          ; [$0089] ← A
$6372  C8        INY              ; Y ← Y+1
$6373  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$6375  85 86     STA $86          ; [$0086] ← A
$6377  B1 7B     LDA ($7B),Y      ; A ← [($7B)+Y]
$6379  85 8A     STA $8A          ; [$008A] ← A
$637B  C8        INY              ; Y ← Y+1
$637C  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$637E  85 87     STA $87          ; [$0087] ← A
$6380  B1 7B     LDA ($7B),Y      ; A ← [($7B)+Y]
$6382  85 8B     STA $8B          ; [$008B] ← A
$6384  C8        INY              ; Y ← Y+1
$6385  B1 76     LDA ($76),Y      ; A ← [($76)+Y]
$6387  85 88     STA $88          ; [$0088] ← A
$6389  B1 7B     LDA ($7B),Y      ; A ← [($7B)+Y]
$638B  85 8C     STA $8C          ; [$008C] ← A
$638D  C8        INY              ; Y ← Y+1
$638E  84 84     STY $84          ; [$0084] ← Y
$6390  A6 7E     LDX $7E          ; X ← [$007E]
$6392  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$6395  85 83     STA $83          ; [$0083] ← A
$6397  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$639A  85 82     STA $82          ; [$0082] ← A
$639C  E6 7E     INC $7E          ; [$007E] ← [$007E]+1
$639E  A6 7F     LDX $7F          ; X ← [$007F]
$63A0  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$63A3  85 8E     STA $8E          ; [$008E] ← A
$63A5  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$63A8  85 8D     STA $8D          ; [$008D] ← A
$63AA  E6 7F     INC $7F          ; [$007F] ← [$007F]+1
$63AC  A5 79     LDA $79          ; A ← [$0079]
$63AE  F0 2D     BEQ $63DD        ; 若 Z=1 则跳转 EraseDrawFlier_NoErase
$63B0  A4 80     LDY $80          ; Y ← [$0080]
$63B2  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63B4  B0 06     BCS $63BC        ; 若 C=1 则跳转 EraseDrawFlier_SkipE0
$63B6  A5 85     LDA $85          ; A ← [$0085]
$63B8  51 82     EOR ($82),Y      ; A ← A ^ [($82)+Y]
$63BA  91 82     STA ($82),Y      ; [($82)+Y] ← A
EraseDrawFlier_SkipE0:
$63BC  C8        INY              ; Y ← Y+1
$63BD  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63BF  B0 06     BCS $63C7        ; 若 C=1 则跳转 EraseDrawFlier_SkipE1
$63C1  A5 86     LDA $86          ; A ← [$0086]
$63C3  51 82     EOR ($82),Y      ; A ← A ^ [($82)+Y]
$63C5  91 82     STA ($82),Y      ; [($82)+Y] ← A
EraseDrawFlier_SkipE1:
$63C7  C8        INY              ; Y ← Y+1
$63C8  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63CA  B0 06     BCS $63D2        ; 若 C=1 则跳转 EraseDrawFlier_SkipE2
$63CC  A5 87     LDA $87          ; A ← [$0087]
$63CE  51 82     EOR ($82),Y      ; A ← A ^ [($82)+Y]
$63D0  91 82     STA ($82),Y      ; [($82)+Y] ← A
EraseDrawFlier_SkipE2:
$63D2  C8        INY              ; Y ← Y+1
$63D3  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63D5  B0 06     BCS $63DD        ; 若 C=1 则跳转 EraseDrawFlier_NoErase
$63D7  A5 88     LDA $88          ; A ← [$0088]
$63D9  51 82     EOR ($82),Y      ; A ← A ^ [($82)+Y]
$63DB  91 82     STA ($82),Y      ; [($82)+Y] ← A
EraseDrawFlier_NoErase:
$63DD  A5 7A     LDA $7A          ; A ← [$007A]
$63DF  F0 2D     BEQ $640E        ; 若 Z=1 则跳转 EraseDrawFlier_NoDraw
$63E1  A4 81     LDY $81          ; Y ← [$0081]
$63E3  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63E5  B0 06     BCS $63ED        ; 若 C=1 则跳转 EraseDrawFlier_SkipDraw0
$63E7  A5 89     LDA $89          ; A ← [$0089]
$63E9  51 8D     EOR ($8D),Y      ; A ← A ^ [($8D)+Y]
$63EB  91 8D     STA ($8D),Y      ; [($8D)+Y] ← A
EraseDrawFlier_SkipDraw0:
$63ED  C8        INY              ; Y ← Y+1
$63EE  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63F0  B0 06     BCS $63F8        ; 若 C=1 则跳转 EraseDrawFlier_SkipDraw1
$63F2  A5 8A     LDA $8A          ; A ← [$008A]
$63F4  51 8D     EOR ($8D),Y      ; A ← A ^ [($8D)+Y]
$63F6  91 8D     STA ($8D),Y      ; [($8D)+Y] ← A
EraseDrawFlier_SkipDraw1:
$63F8  C8        INY              ; Y ← Y+1
$63F9  C0 26     CPY #$26         ; 比较 Y 与 #$26
$63FB  B0 06     BCS $6403        ; 若 C=1 则跳转 EraseDrawFlier_SkipDraw2
$63FD  A5 8B     LDA $8B          ; A ← [$008B]
$63FF  51 8D     EOR ($8D),Y      ; A ← A ^ [($8D)+Y]
$6401  91 8D     STA ($8D),Y      ; [($8D)+Y] ← A
EraseDrawFlier_SkipDraw2:
$6403  C8        INY              ; Y ← Y+1
$6404  C0 26     CPY #$26         ; 比较 Y 与 #$26
$6406  B0 06     BCS $640E        ; 若 C=1 则跳转 EraseDrawFlier_NoDraw
$6408  A5 8C     LDA $8C          ; A ← [$008C]
$640A  51 8D     EOR ($8D),Y      ; A ← A ^ [($8D)+Y]
$640C  91 8D     STA ($8D),Y      ; [($8D)+Y] ← A
EraseDrawFlier_NoDraw:
$640E  A4 84     LDY $84          ; Y ← [$0084]
$6410  C0 26     CPY #$26         ; 比较 Y 与 #$26
$6412  B0 03     BCS $6417        ; 若 C=1 则跳转 EraseDrawFlier_Return
$6414  4C 6A 63  JMP $636A        ; 跳转 EraseDrawFlier_DrawLoop
EraseDrawFlier_Return:
$6417  60        RTS              ; 返回

flier_bmp_off:
$6418  00 28 50 78 A0 C8 F0     .byte $00,$28,$50,$78,$A0,$C8,$F0 ; 飞机位图偏移表  "(Px Hp"

flier_addrs:
$641F  2A 64 2A 64 42 65 5A 66  .byte $2A,$64,$2A,$64,$42,$65,$5A,$66 ; 飞机精灵地址表  "*d*dBeZf"
$6427  72 67 00                 .byte $72,$67,$00

heli_right:
$642A  00 60 7F 00 00 20 00 00  .byte $00,$60,$7F,$00,$00,$20,$00,$00 ; 直升机朝右位图
$6432  04 70 00 00 06 7C 1F 00  .byte $04,$70,$00,$00,$06,$7C,$1F,$00
$643A  0C 78 30 00 78 7F 7F 00  .byte $0C,$78,$30,$00,$78,$7F,$7F,$00
$6442  78 7F 3F 00 00 7F 0F 00  .byte $78,$7F,$3F,$00,$00,$7F,$0F,$00
$644A  00 10 42 00 00 7C 3F 00  .byte $00,$10,$42,$00,$00,$7C,$3F,$00
$6452  60 7F 00 00 00 40 00 00  .byte $60,$7F,$00,$00,$00,$40,$00,$00
$645A  00 60 01 00 4C 78 3F 00  .byte $00,$60,$01,$00,$4C,$78,$3F,$00
$6462  18 70 61 00 72 7F 7F 01  .byte $18,$70,$61,$00,$72,$7F,$7F,$01
$646A  60 7F 7F 00 00 7E 1F 00  .byte $60,$7F,$7F,$00,$00,$7E,$1F,$00
$6472  00 20 04 01 00 78 7F 00  .byte $00,$20,$04,$01,$00,$78,$7F,$00
$647A  00 00 7F 03 00 00 01 00  .byte $00,$00,$7F,$03,$00,$00,$01,$00
$6482  08 40 03 00 18 70 7F 00  .byte $08,$40,$03,$00,$18,$70,$7F,$00
$648A  30 60 43 01 60 7F 7F 03  .byte $30,$60,$43,$01,$60,$7F,$7F,$03
$6492  40 7F 7F 01 00 7C 3F 00  .byte $40,$7F,$7F,$01,$00,$7C,$3F,$00
$649A  00 40 08 02 00 70 7F 01  .byte $00,$40,$08,$02,$00,$70,$7F,$01
$64A2  00 7F 03 00 00 00 02 00  .byte $00,$7F,$03,$00,$00,$00,$02,$00
$64AA  00 01 07 00 30 60 7F 01  .byte $00,$01,$07,$00,$30,$60,$7F,$01
$64B2  60 40 07 03 40 7F 7F 07  .byte $60,$40,$07,$03,$40,$7F,$7F,$07
$64BA  10 7F 7F 03 00 78 7F 00  .byte $10,$7F,$7F,$03,$00,$78,$7F,$00
$64C2  00 00 11 04 00 60 7F 03  .byte $00,$00,$11,$04,$00,$60,$7F,$03
$64CA  00 00 7C 0F 00 00 04 00  .byte $00,$00,$7C,$0F,$00,$00,$04,$00
$64D2  00 00 0E 00 70 40 7F 03  .byte $00,$00,$0E,$00,$70,$40,$7F,$03
$64DA  40 01 0F 06 00 7F 7F 0F  .byte $40,$01,$0F,$06,$00,$7F,$7F,$0F
$64E2  00 7E 7F 07 00 70 7F 01  .byte $00,$7E,$7F,$07,$00,$70,$7F,$01
$64EA  00 00 22 08 00 40 7F 07  .byte $00,$00,$22,$08,$00,$40,$7F,$07
$64F2  00 7C 0F 00 00 00 08 00  .byte $00,$7C,$0F,$00,$00,$00,$08,$00
$64FA  00 02 1C 00 40 01 7F 07  .byte $00,$02,$1C,$00,$40,$01,$7F,$07
$6502  00 03 1E 0C 00 7E 7F 1F  .byte $00,$03,$1E,$0C,$00,$7E,$7F,$1F
$650A  00 7D 7F 0F 00 60 7F 03  .byte $00,$7D,$7F,$0F,$00,$60,$7F,$03
$6512  00 00 44 10 00 00 7F 0F  .byte $00,$00,$44,$10,$00,$00,$7F,$0F
$651A  00 00 70 3F 00 00 10 00  .byte $00,$00,$70,$3F,$00,$00,$10,$00
$6522  00 00 38 00 00 03 7E 0F  .byte $00,$00,$38,$00,$00,$03,$7E,$0F
$652A  40 16 3C 18 00 7C 7F 3F  .byte $40,$16,$3C,$18,$00,$7C,$7F,$3F
$6532  00 78 7F 1F 00 40 7F 07  .byte $00,$78,$7F,$1F,$00,$40,$7F,$07
$653A  00 00 08 21 00 00 7E 1F  .byte $00,$00,$08,$21,$00,$00,$7E,$1F

heli_left:
$6542  7F 03 00 00 00 02 00 00  .byte $7F,$03,$00,$00,$00,$02,$00,$00 ; 直升机朝左位图
$654A  00 07 10 00 7C 1F 30 00  .byte $00,$07,$10,$00,$7C,$1F,$30,$00
$6552  06 0F 18 00 7F 7F 0F 00  .byte $06,$0F,$18,$00,$7F,$7F,$0F,$00
$655A  7E 7F 0F 00 78 7F 00 00  .byte $7E,$7F,$0F,$00,$78,$7F,$00,$00
$6562  21 04 00 00 7E 1F 00 00  .byte $21,$04,$00,$00,$7E,$1F,$00,$00
$656A  00 7C 0F 00 00 04 00 00  .byte $00,$7C,$0F,$00,$00,$04,$00,$00
$6572  00 0E 00 00 78 3F 64 00  .byte $00,$0E,$00,$00,$78,$3F,$64,$00
$657A  0C 1E 30 00 7E 7F 1F 01  .byte $0C,$1E,$30,$00,$7E,$7F,$1F,$01
$6582  7C 7F 0F 00 70 7F 01 00  .byte $7C,$7F,$0F,$00,$70,$7F,$01,$00
$658A  42 08 00 00 7C 3F 00 00  .byte $42,$08,$00,$00,$7C,$3F,$00,$00
$6592  7C 0F 00 00 00 08 00 00  .byte $7C,$0F,$00,$00,$00,$08,$00,$00
$659A  00 1C 00 01 70 7F 40 01  .byte $00,$1C,$00,$01,$70,$7F,$40,$01
$65A2  18 3C 60 00 7C 7F 3F 00  .byte $18,$3C,$60,$00,$7C,$7F,$3F,$00
$65AA  78 7F 1F 00 60 7F 03 00  .byte $78,$7F,$1F,$00,$60,$7F,$03,$00
$65B2  04 11 00 00 78 7F 00 00  .byte $04,$11,$00,$00,$78,$7F,$00,$00
$65BA  00 70 3F 00 00 10 00 00  .byte $00,$70,$3F,$00,$00,$10,$00,$00
$65C2  00 38 20 00 60 7F 01 03  .byte $00,$38,$20,$00,$60,$7F,$01,$03
$65CA  30 78 40 01 78 7F 7F 00  .byte $30,$78,$40,$01,$78,$7F,$7F,$00
$65D2  70 7F 3F 02 40 7F 07 00  .byte $70,$7F,$3F,$02,$40,$7F,$07,$00
$65DA  08 22 00 00 70 7F 01 00  .byte $08,$22,$00,$00,$70,$7F,$01,$00
$65E2  70 3F 00 00 00 20 00 00  .byte $70,$3F,$00,$00,$00,$20,$00,$00
$65EA  00 70 00 00 40 7F 03 0E  .byte $00,$70,$00,$00,$40,$7F,$03,$0E
$65F2  60 70 01 03 70 7F 7F 01  .byte $60,$70,$01,$03,$70,$7F,$7F,$01
$65FA  60 7F 7F 00 00 7F 0F 00  .byte $60,$7F,$7F,$00,$00,$7F,$0F,$00
$6602  10 44 00 00 60 7F 03 00  .byte $10,$44,$00,$00,$60,$7F,$03,$00
$660A  00 40 7F 01 00 40 00 00  .byte $00,$40,$7F,$01,$00,$40,$00,$00
$6612  00 60 01 02 00 7F 07 0C  .byte $00,$60,$01,$02,$00,$7F,$07,$0C
$661A  40 61 03 06 60 7F 7F 03  .byte $40,$61,$03,$06,$60,$7F,$7F,$03
$6622  40 7F 7F 05 00 7E 1F 00  .byte $40,$7F,$7F,$05,$00,$7E,$1F,$00
$662A  20 08 01 00 40 7F 07 00  .byte $20,$08,$01,$00,$40,$7F,$07,$00
$6632  40 7F 01 00 00 00 01 00  .byte $40,$7F,$01,$00,$00,$00,$01,$00
$663A  00 40 03 00 00 7E 0F 18  .byte $00,$40,$03,$00,$00,$7E,$0F,$18
$6642  00 43 07 2D 40 7F 7F 07  .byte $00,$43,$07,$2D,$40,$7F,$7F,$07
$664A  00 7F 7F 03 00 7C 3F 00  .byte $00,$7F,$7F,$03,$00,$7C,$3F,$00
$6652  40 10 02 00 00 7F 0F 00  .byte $40,$10,$02,$00,$00,$7F,$0F,$00

bomber_right:
$665A  00 00 00 00 1C 00 00 00  .byte $00,$00,$00,$00,$1C,$00,$00,$00 ; 轰炸机朝右位图
$6662  3C 00 00 00 7C 00 00 00  .byte $3C,$00,$00,$00,$7C,$00,$00,$00
$666A  44 7F 0F 00 7C 7F 3B 00  .byte $44,$7F,$0F,$00,$7C,$7F,$3B,$00
$6672  60 01 7F 00 74 7F 3F 00  .byte $60,$01,$7F,$00,$74,$7F,$3F,$00
$667A  70 7F 0F 00 00 00 00 00  .byte $70,$7F,$0F,$00,$00,$00,$00,$00
$6682  00 00 00 00 38 00 00 00  .byte $00,$00,$00,$00,$38,$00,$00,$00
$668A  78 00 00 00 78 01 00 00  .byte $78,$00,$00,$00,$78,$01,$00,$00
$6692  08 7F 1F 00 78 7F 77 00  .byte $08,$7F,$1F,$00,$78,$7F,$77,$00
$669A  60 03 7E 01 54 7F 7F 00  .byte $60,$03,$7E,$01,$54,$7F,$7F,$00
$66A2  40 7F 1F 00 00 00 00 00  .byte $40,$7F,$1F,$00,$00,$00,$00,$00
$66AA  00 00 00 00 70 00 00 00  .byte $00,$00,$00,$00,$70,$00,$00,$00
$66B2  70 01 00 00 70 03 00 00  .byte $70,$01,$00,$00,$70,$03,$00,$00
$66BA  10 7E 3F 00 70 7F 6B 01  .byte $10,$7E,$3F,$00,$70,$7F,$6B,$01
$66C2  10 07 7C 03 40 7F 7F 01  .byte $10,$07,$7C,$03,$40,$7F,$7F,$01
$66CA  10 7F 3F 00 00 00 00 00  .byte $10,$7F,$3F,$00,$00,$00,$00,$00
$66D2  00 00 00 00 60 01 00 00  .byte $00,$00,$00,$00,$60,$01,$00,$00
$66DA  60 03 00 00 60 07 00 00  .byte $60,$03,$00,$00,$60,$07,$00,$00
$66E2  20 7C 7F 00 60 7F 5F 03  .byte $20,$7C,$7F,$00,$60,$7F,$5F,$03
$66EA  00 0F 78 07 08 7E 7F 03  .byte $00,$0F,$78,$07,$08,$7E,$7F,$03
$66F2  40 7E 7F 00 00 00 00 00  .byte $40,$7E,$7F,$00,$00,$00,$00,$00
$66FA  00 00 00 00 40 03 00 00  .byte $00,$00,$00,$00,$40,$03,$00,$00
$6702  40 07 00 00 40 0F 00 00  .byte $40,$07,$00,$00,$40,$0F,$00,$00
$670A  40 78 7F 01 40 7F 3F 07  .byte $40,$78,$7F,$01,$40,$7F,$3F,$07
$6712  00 1D 70 0F 40 7C 7F 07  .byte $00,$1D,$70,$0F,$40,$7C,$7F,$07
$671A  00 7D 7F 01 00 00 00 00  .byte $00,$7D,$7F,$01,$00,$00,$00,$00
$6722  00 00 00 00 00 07 00 00  .byte $00,$00,$00,$00,$00,$07,$00,$00
$672A  00 0F 00 00 00 1F 00 00  .byte $00,$0F,$00,$00,$00,$1F,$00,$00
$6732  00 71 7F 03 00 7F 7F 0E  .byte $00,$71,$7F,$03,$00,$7F,$7F,$0E
$673A  00 38 60 1F 40 7A 7F 0F  .byte $00,$38,$60,$1F,$40,$7A,$7F,$0F
$6742  00 7C 7F 03 00 00 00 00  .byte $00,$7C,$7F,$03,$00,$00,$00,$00
$674A  00 00 00 00 00 0E 00 00  .byte $00,$00,$00,$00,$00,$0E,$00,$00
$6752  00 1E 00 00 00 3E 00 00  .byte $00,$1E,$00,$00,$00,$3E,$00,$00
$675A  00 62 7F 07 00 7E 7F 1D  .byte $00,$62,$7F,$07,$00,$7E,$7F,$1D
$6762  00 74 40 3F 40 70 7F 1F  .byte $00,$74,$40,$3F,$40,$70,$7F,$1F ; "t@?@p"
$676A  00 72 7F 07 00 00 00 00  .byte $00,$72,$7F,$07,$00,$00,$00,$00

bomber_left:
$6772  00 00 00 00 00 00 1C 00  .byte $00,$00,$00,$00,$00,$00,$1C,$00 ; 轰炸机朝左位图
$677A  00 00 1E 00 00 00 1F 00  .byte $00,$00,$1E,$00,$00,$00,$1F,$00
$6782  78 7F 11 00 6E 7F 1F 00  .byte $78,$7F,$11,$00,$6E,$7F,$1F,$00
$678A  7F 40 03 00 7E 7F 17 00  .byte $7F,$40,$03,$00,$7E,$7F,$17,$00
$6792  78 7F 07 00 00 00 00 00  .byte $78,$7F,$07,$00,$00,$00,$00,$00
$679A  00 00 00 00 00 00 38 00  .byte $00,$00,$00,$00,$00,$00,$38,$00
$67A2  00 00 3C 00 00 00 3E 00  .byte $00,$00,$3C,$00,$00,$00,$3E,$00
$67AA  70 7F 23 00 5C 7F 3F 00  .byte $70,$7F,$23,$00,$5C,$7F,$3F,$00
$67B2  7E 01 0F 00 7C 7F 57 00  .byte $7E,$01,$0F,$00,$7C,$7F,$57,$00
$67BA  70 7F 07 00 00 00 00 00  .byte $70,$7F,$07,$00,$00,$00,$00,$00
$67C2  00 00 00 00 00 00 70 00  .byte $00,$00,$00,$00,$00,$00,$70,$00
$67CA  00 00 78 00 00 00 7C 00  .byte $00,$00,$78,$00,$00,$00,$7C,$00
$67D2  60 7F 47 00 38 7F 7F 00  .byte $60,$7F,$47,$00,$38,$7F,$7F,$00
$67DA  7C 03 4E 00 78 7F 1F 00  .byte $7C,$03,$4E,$00,$78,$7F,$1F,$00
$67E2  60 7F 4F 00 00 00 00 00  .byte $60,$7F,$4F,$00,$00,$00,$00,$00
$67EA  00 00 00 00 00 00 60 01  .byte $00,$00,$00,$00,$00,$00,$60,$01
$67F2  00 00 70 01 00 00 78 01  .byte $00,$00,$70,$01,$00,$00,$78,$01
$67FA  40 7F 0F 01 70 7E 7F 01  .byte $40,$7F,$0F,$01,$70,$7E,$7F,$01
$6802  78 07 3C 00 70 7F 1F 04  .byte $78,$07,$3C,$00,$70,$7F,$1F,$04
$680A  40 7F 5F 00 00 00 00 00  .byte $40,$7F,$5F,$00,$00,$00,$00,$00
$6812  00 00 00 00 00 00 40 03  .byte $00,$00,$00,$00,$00,$00,$40,$03
$681A  00 00 60 03 00 00 70 03  .byte $00,$00,$60,$03,$00,$00,$70,$03
$6822  00 7F 1F 02 60 7D 7F 03  .byte $00,$7F,$1F,$02,$60,$7D,$7F,$03
$682A  70 0F 38 01 60 7F 3F 02  .byte $70,$0F,$38,$01,$60,$7F,$3F,$02
$6832  00 7F 3F 01 00 00 00 00  .byte $00,$7F,$3F,$01,$00,$00,$00,$00
$683A  00 00 00 00 00 00 00 07  .byte $00,$00,$00,$00,$00,$00,$00,$07
$6842  00 00 40 07 00 00 60 07  .byte $00,$00,$40,$07,$00,$00,$60,$07
$684A  00 7E 3F 04 40 7B 7F 07  .byte $00,$7E,$3F,$04,$40,$7B,$7F,$07
$6852  60 1F 70 00 40 7F 7F 0A  .byte $60,$1F,$70,$00,$40,$7F,$7F,$0A
$685A  00 7E 7F 01 00 00 00 00  .byte $00,$7E,$7F,$01,$00,$00,$00,$00
$6862  00 00 00 00 00 00 00 0E  .byte $00,$00,$00,$00,$00,$00,$00,$0E
$686A  00 00 00 0F 00 00 40 0F  .byte $00,$00,$00,$0F,$00,$00,$40,$0F
$6872  00 7C 7F 08 00 77 7F 0F  .byte $00,$7C,$7F,$08,$00,$77,$7F,$0F
$687A  40 3F 60 05 00 7F 7F 21  .byte $40,$3F,$60,$05,$00,$7F,$7F,$21
$6882  00 7C 7F 09 00 00 00 00  .byte $00,$7C,$7F,$09,$00,$00,$00,$00

; ── $688A  test_flier_shot  [flier] ──
; Test a shell against flier sprite masks (hand-written JS).

test_flier_shot:
$688A  8D 23 69  STA $6923        ; [TestFlierShot_flier_c_pixel $6923] ← A
$688D  8E 24 69  STX $6924        ; [TestFlierShot_flier_c_x_hi $6924] ← X
$6890  8C 25 69  STY $6925        ; [TestFlierShot_flier_c_y $6925] ← Y
$6893  A2 00     LDX #$00         ; X ← #$00
TestFlierShot_Loop:
$6895  8E 26 69  STX $6926        ; [TestFlierShot_flier_c_idx $6926] ← X
$6898  BD 45 43  LDA $4345,X      ; A ← [$4345+X]
$689B  F0 4F     BEQ $68EC        ; 若 Z=1 则跳转 TestFlierShot_Next
$689D  BD 49 43  LDA $4349,X      ; A ← [flier_status $4349+X]
$68A0  F0 4A     BEQ $68EC        ; 若 Z=1 则跳转 TestFlierShot_Next
$68A2  38        SEC              ; 置进位 C
$68A3  AD 24 69  LDA $6924        ; A ← [TestFlierShot_flier_c_x_hi $6924]
$68A6  FD 47 43  SBC $4347,X      ; A ← A - [flier_old_x_hi $4347+X] - (1-C)
$68A9  C9 04     CMP #$04         ; 比较 A 与 #$04
$68AB  B0 3F     BCS $68EC        ; 若 C=1 则跳转 TestFlierShot_Next
$68AD  A8        TAY              ; Y ← A
$68AE  38        SEC              ; 置进位 C
$68AF  AD 25 69  LDA $6925        ; A ← [TestFlierShot_flier_c_y $6925]
$68B2  FD 46 43  SBC $4346,X      ; A ← A - [flier_old_y $4346+X] - (1-C)
$68B5  C9 0A     CMP #$0A         ; 比较 A 与 #$0A
$68B7  B0 33     BCS $68EC        ; 若 C=1 则跳转 TestFlierShot_Next
$68B9  0A        ASL A            ; A ← 左移一位
$68BA  0A        ASL A            ; A ← 左移一位
$68BB  84 74     STY $74          ; [$0074] ← Y
$68BD  65 74     ADC $74          ; A ← A + [$0074] + C
$68BF  8D 27 69  STA $6927        ; [TestFlierShot_flier_c_off $6927] ← A
$68C2  BC 48 43  LDY $4348,X      ; Y ← [flier_old_x_lo $4348+X]
$68C5  B9 18 64  LDA $6418,Y      ; A ← [flier_bmp_off $6418+Y]
$68C8  BC 45 43  LDY $4345,X      ; Y ← [$4345+X]
$68CB  18        CLC              ; 清进位 C
$68CC  79 1F 64  ADC $641F,Y      ; A ← A + [flier_addrs $641F+Y] + C
$68CF  85 74     STA $74          ; [$0074] ← A
$68D1  B9 20 64  LDA $6420,Y      ; A ← [$6420+Y]
$68D4  85 75     STA $75          ; [$0075] ← A
$68D6  90 02     BCC $68DA        ; 若 C=0 则跳转 TestFlierShot_NoInc
$68D8  E6 75     INC $75          ; [$0075] ← [$0075]+1
TestFlierShot_NoInc:
$68DA  AC 27 69  LDY $6927        ; Y ← [TestFlierShot_flier_c_off $6927]
$68DD  B1 74     LDA ($74),Y      ; A ← [($74)+Y]
$68DF  2D 23 69  AND $6923        ; A ← A & [TestFlierShot_flier_c_pixel $6923]
$68E2  F0 08     BEQ $68EC        ; 若 Z=1 则跳转 TestFlierShot_Next
$68E4  A9 00     LDA #$00         ; A ← #$00
$68E6  9D 49 43  STA $4349,X      ; [flier_status $4349+X] ← A
$68E9  4C F8 68  JMP $68F8        ; 跳转 TestFlierShot_FlierHit
TestFlierShot_Next:
$68EC  AD 26 69  LDA $6926        ; A ← [TestFlierShot_flier_c_idx $6926]
$68EF  18        CLC              ; 清进位 C
$68F0  69 0A     ADC #$0A         ; A ← A + #$0A + C
$68F2  AA        TAX              ; X ← A
$68F3  C9 28     CMP #$28         ; 比较 A 与 #$28
$68F5  90 9E     BCC $6895        ; 若 C=0 则跳转 TestFlierShot_Loop
$68F7  60        RTS              ; 返回
TestFlierShot_FlierHit:
$68F8  A9 02     LDA #$02         ; A ← #$02
$68FA  48        PHA              ; 压栈 A
$68FB  BD 47 43  LDA $4347,X      ; A ← [flier_old_x_hi $4347+X]
$68FE  48        PHA              ; 压栈 A
$68FF  BD 48 43  LDA $4348,X      ; A ← [flier_old_x_lo $4348+X]
$6902  48        PHA              ; 压栈 A
$6903  BD 46 43  LDA $4346,X      ; A ← [flier_old_y $4346+X]
$6906  48        PHA              ; 压栈 A
$6907  BD 4D 43  LDA $434D,X      ; A ← [flier_x_vel $434D+X]
$690A  48        PHA              ; 压栈 A
$690B  BD 4E 43  LDA $434E,X      ; A ← [flier_y_vel $434E+X]
$690E  48        PHA              ; 压栈 A
$690F  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$6912  A9 08     LDA #$08         ; A ← #$08
$6914  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
$6917  A9 05     LDA #$05         ; A ← #$05
$6919  A2 00     LDX #$00         ; X ← #$00
$691B  8E D6 6C  STX $6CD6        ; [sound_event_ctr $6CD6] ← X
$691E  20 B8 5B  JSR $5BB8        ; 调用 increase_score
$6921  18        CLC              ; 清进位 C
$6922  60        RTS              ; 返回

TestFlierShot_flier_c_pixel:
$6923  00                       .byte $00 ; TestFlierShot_flier_c_pixel

TestFlierShot_flier_c_x_hi:
$6924  00                       .byte $00 ; TestFlierShot_flier_c_x_hi

TestFlierShot_flier_c_y:
$6925  00                       .byte $00 ; TestFlierShot_flier_c_y

TestFlierShot_flier_c_idx:
$6926  00                       .byte $00 ; TestFlierShot_flier_c_idx

TestFlierShot_flier_c_off:
$6927  00                       .byte $00 ; TestFlierShot_flier_c_off

; ── $6928  try_drop_bomb  [bomb] ──
; Pick a bomber lane and drop a bomb if conditions allow (hand-written JS).

try_drop_bomb:
$6928  AD DA 42  LDA $42DA        ; A ← [$42DA]
$692B  F0 0A     BEQ $6937        ; 若 Z=1 则跳转 TryDropBomb_Return_6937
$692D  AD D9 42  LDA $42D9        ; A ← [delay_ctr $42D9]
$6930  D0 05     BNE $6937        ; 若 Z=0 则跳转 TryDropBomb_Return_6937
$6932  AD DB 42  LDA $42DB        ; A ← [bomb_drop_ctr $42DB]
$6935  D0 01     BNE $6938        ; 若 Z=0 则跳转 TryDropBomb_DoDrop
TryDropBomb_Return_6937:
$6937  60        RTS              ; 返回
TryDropBomb_DoDrop:
$6938  A2 02     LDX #$02         ; X ← #$02
TryDropBomb_Loop_693A:
$693A  CA        DEX              ; X ← X-1
$693B  30 78     BMI $69B5        ; 若 N=1 则跳转 TryDropBomb_Return_69B5
$693D  BD 51 6B  LDA $6B51,X      ; A ← [bomb_status $6B51+X]
$6940  1D 49 6B  ORA $6B49,X      ; A ← A | [bomb_old_status $6B49+X]
$6943  D0 F5     BNE $693A        ; 若 Z=0 则跳转 TryDropBomb_Loop_693A
$6945  86 76     STX $76          ; [$0076] ← X
$6947  A0 00     LDY #$00         ; Y ← #$00
TryDropBomb_Loop_6949:
$6949  B9 45 43  LDA $4345,Y      ; A ← [$4345+Y]
$694C  F0 5E     BEQ $69AC        ; 若 Z=1 则跳转 TryDropBomb_Next
$694E  B9 4D 43  LDA $434D,Y      ; A ← [flier_x_vel $434D+Y]
$6951  30 0F     BMI $6962        ; 若 N=1 则跳转 TryDropBomb_FlyLeft
$6953  B9 47 43  LDA $4347,Y      ; A ← [flier_old_x_hi $4347+Y]
$6956  C9 04     CMP #$04         ; 比较 A 与 #$04
$6958  90 52     BCC $69AC        ; 若 C=0 则跳转 TryDropBomb_Next
$695A  C9 08     CMP #$08         ; 比较 A 与 #$08
$695C  B0 4E     BCS $69AC        ; 若 C=1 则跳转 TryDropBomb_Next
$695E  69 03     ADC #$03         ; A ← A + #$03 + C
$6960  90 0D     BCC $696F        ; 若 C=0 则跳转 TryDropBomb_TryDrop
TryDropBomb_FlyLeft:
$6962  B9 47 43  LDA $4347,Y      ; A ← [flier_old_x_hi $4347+Y]
$6965  C9 1C     CMP #$1C         ; 比较 A 与 #$1C
$6967  90 43     BCC $69AC        ; 若 C=0 则跳转 TryDropBomb_Next
$6969  C9 20     CMP #$20         ; 比较 A 与 #$20
$696B  B0 3F     BCS $69AC        ; 若 C=1 则跳转 TryDropBomb_Next
$696D  E9 00     SBC #$00         ; A ← A - #$00 - (1-C)
TryDropBomb_TryDrop:
$696F  A6 76     LDX $76          ; X ← [$0076]
$6971  9D 55 6B  STA $6B55,X      ; [bomb_x_hi $6B55+X] ← A
$6974  18        CLC              ; 清进位 C
$6975  69 08     ADC #$08         ; A ← A + #$08 + C
$6977  85 78     STA $78          ; [$0078] ← A
$6979  38        SEC              ; 置进位 C
$697A  E9 0D     SBC #$0D         ; A ← A - #$0D - (1-C)
$697C  85 77     STA $77          ; [$0077] ← A
$697E  B9 46 43  LDA $4346,Y      ; A ← [flier_old_y $4346+Y]
$6981  CD 77 62  CMP $6277        ; 比较 A 与 [flier_rows $6277]
$6984  D0 30     BNE $69B6        ; 若 Z=0 则跳转 TryDropBomb_DropBomb
$6986  A2 00     LDX #$00         ; X ← #$00
TryDropBomb_CheckLoop:
$6988  86 74     STX $74          ; [$0074] ← X
$698A  C4 74     CPY $74          ; 比较 Y 与 [$0074]
$698C  F0 13     BEQ $69A1        ; 若 Z=1 则跳转 TryDropBomb_Next1
$698E  BD 46 43  LDA $4346,X      ; A ← [flier_old_y $4346+X]
$6991  CD 77 62  CMP $6277        ; 比较 A 与 [flier_rows $6277]
$6994  F0 0B     BEQ $69A1        ; 若 Z=1 则跳转 TryDropBomb_Next1
$6996  BD 47 43  LDA $4347,X      ; A ← [flier_old_x_hi $4347+X]
$6999  C5 77     CMP $77          ; 比较 A 与 [$0077]
$699B  90 04     BCC $69A1        ; 若 C=0 则跳转 TryDropBomb_Next1
$699D  C5 78     CMP $78          ; 比较 A 与 [$0078]
$699F  90 0B     BCC $69AC        ; 若 C=0 则跳转 TryDropBomb_Next
TryDropBomb_Next1:
$69A1  8A        TXA              ; A ← X
$69A2  18        CLC              ; 清进位 C
$69A3  69 0A     ADC #$0A         ; A ← A + #$0A + C
$69A5  AA        TAX              ; X ← A
$69A6  E0 28     CPX #$28         ; 比较 X 与 #$28
$69A8  90 DE     BCC $6988        ; 若 C=0 则跳转 TryDropBomb_CheckLoop
$69AA  B0 0A     BCS $69B6        ; 若 C=1 则跳转 TryDropBomb_DropBomb
TryDropBomb_Next:
$69AC  98        TYA              ; A ← Y
$69AD  18        CLC              ; 清进位 C
$69AE  69 0A     ADC #$0A         ; A ← A + #$0A + C
$69B0  A8        TAY              ; Y ← A
$69B1  C0 28     CPY #$28         ; 比较 Y 与 #$28
$69B3  90 94     BCC $6949        ; 若 C=0 则跳转 TryDropBomb_Loop_6949
TryDropBomb_Return_69B5:
$69B5  60        RTS              ; 返回
TryDropBomb_DropBomb:
$69B6  A6 76     LDX $76          ; X ← [$0076]
$69B8  B9 4D 43  LDA $434D,Y      ; A ← [flier_x_vel $434D+Y]
$69BB  9D 51 6B  STA $6B51,X      ; [bomb_status $6B51+X] ← A
$69BE  B9 48 43  LDA $4348,Y      ; A ← [flier_old_x_lo $4348+Y]
$69C1  9D 53 6B  STA $6B53,X      ; [bomb_x_lo $6B53+X] ← A
$69C4  B9 46 43  LDA $4346,Y      ; A ← [flier_old_y $4346+Y]
$69C7  18        CLC              ; 清进位 C
$69C8  69 0B     ADC #$0B         ; A ← A + #$0B + C
$69CA  9D 57 6B  STA $6B57,X      ; [bomb_y $6B57+X] ← A
$69CD  A9 00     LDA #$00         ; A ← #$00
$69CF  9D 59 6B  STA $6B59,X      ; [bomb_vel_idx $6B59+X] ← A
$69D2  CE DB 42  DEC $42DB        ; [bomb_drop_ctr $42DB] ← [bomb_drop_ctr $42DB]-1
$69D5  60        RTS              ; 返回

; ── $69D6  update_bombs  [bomb] ──
; Move bombs, erase old sprites, detect ground/gun impact (hand-written JS).

update_bombs:
$69D6  A2 00     LDX #$00         ; X ← #$00
$69D8  8E D7 6C  STX $6CD7        ; [$6CD7] ← X
$69DB  86 7F     STX $7F          ; [$007F] ← X
UpdateBombs_Loop:
$69DD  86 76     STX $76          ; [$0076] ← X
$69DF  A9 00     LDA #$00         ; A ← #$00
$69E1  85 81     STA $81          ; [$0081] ← A
$69E3  BD 49 6B  LDA $6B49,X      ; A ← [bomb_old_status $6B49+X]
$69E6  F0 11     BEQ $69F9        ; 若 Z=1 则跳转 UpdateBombs_SkipErase
$69E8  BD 4F 6B  LDA $6B4F,X      ; A ← [bomb_old_y $6B4F+X]
$69EB  85 77     STA $77          ; [$0077] ← A
$69ED  BC 4D 6B  LDY $6B4D,X      ; Y ← [bomb_old_x_hi $6B4D+X]
$69F0  BD 4B 6B  LDA $6B4B,X      ; A ← [bomb_old_x_lo $6B4B+X]
$69F3  AA        TAX              ; X ← A
$69F4  20 87 6A  JSR $6A87        ; 调用 draw_bomb
$69F7  A6 76     LDX $76          ; X ← [$0076]
UpdateBombs_SkipErase:
$69F9  BD 51 6B  LDA $6B51,X      ; A ← [bomb_status $6B51+X]
$69FC  9D 49 6B  STA $6B49,X      ; [bomb_old_status $6B49+X] ← A
$69FF  F0 7D     BEQ $6A7E        ; 若 Z=1 则跳转 UpdateBombs_Next
$6A01  E6 7F     INC $7F          ; [$007F] ← [$007F]+1
$6A03  BD 57 6B  LDA $6B57,X      ; A ← [bomb_y $6B57+X]
$6A06  85 77     STA $77          ; [$0077] ← A
$6A08  BC 55 6B  LDY $6B55,X      ; Y ← [bomb_x_hi $6B55+X]
$6A0B  BD 53 6B  LDA $6B53,X      ; A ← [bomb_x_lo $6B53+X]
$6A0E  AA        TAX              ; X ← A
$6A0F  20 87 6A  JSR $6A87        ; 调用 draw_bomb
$6A12  EE D7 6C  INC $6CD7        ; [$6CD7] ← [$6CD7]+1
$6A15  C6 7F     DEC $7F          ; [$007F] ← [$007F]-1
$6A17  A6 76     LDX $76          ; X ← [$0076]
$6A19  BC 59 6B  LDY $6B59,X      ; Y ← [bomb_vel_idx $6B59+X]
$6A1C  BD 55 6B  LDA $6B55,X      ; A ← [bomb_x_hi $6B55+X]
$6A1F  9D 4D 6B  STA $6B4D,X      ; [bomb_old_x_hi $6B4D+X] ← A
$6A22  BD 51 6B  LDA $6B51,X      ; A ← [bomb_status $6B51+X]
$6A25  30 16     BMI $6A3D        ; 若 N=1 则跳转 UpdateBombs_ToLeft
$6A27  BD 53 6B  LDA $6B53,X      ; A ← [bomb_x_lo $6B53+X]
$6A2A  9D 4B 6B  STA $6B4B,X      ; [bomb_old_x_lo $6B4B+X] ← A
$6A2D  18        CLC              ; 清进位 C
$6A2E  79 5B 6B  ADC $6B5B,Y      ; A ← A + [bomb_dx $6B5B+Y] + C
$6A31  C9 07     CMP #$07         ; 比较 A 与 #$07
$6A33  90 19     BCC $6A4E        ; 若 C=0 则跳转 UpdateBombs_NoOvfl
$6A35  E9 07     SBC #$07         ; A ← A - #$07 - (1-C)
$6A37  FE 55 6B  INC $6B55,X      ; [bomb_x_hi $6B55+X] ← [bomb_x_hi $6B55+X]+1
$6A3A  4C 4E 6A  JMP $6A4E        ; 跳转 UpdateBombs_NoOvfl
UpdateBombs_ToLeft:
$6A3D  BD 53 6B  LDA $6B53,X      ; A ← [bomb_x_lo $6B53+X]
$6A40  9D 4B 6B  STA $6B4B,X      ; [bomb_old_x_lo $6B4B+X] ← A
$6A43  38        SEC              ; 置进位 C
$6A44  F9 5B 6B  SBC $6B5B,Y      ; A ← A - [bomb_dx $6B5B+Y] - (1-C)
$6A47  B0 05     BCS $6A4E        ; 若 C=1 则跳转 UpdateBombs_NoOvfl
$6A49  69 07     ADC #$07         ; A ← A + #$07 + C
$6A4B  DE 55 6B  DEC $6B55,X      ; [bomb_x_hi $6B55+X] ← [bomb_x_hi $6B55+X]-1
UpdateBombs_NoOvfl:
$6A4E  9D 53 6B  STA $6B53,X      ; [bomb_x_lo $6B53+X] ← A
$6A51  FE 59 6B  INC $6B59,X      ; [bomb_vel_idx $6B59+X] ← [bomb_vel_idx $6B59+X]+1
$6A54  BD 57 6B  LDA $6B57,X      ; A ← [bomb_y $6B57+X]
$6A57  9D 4F 6B  STA $6B4F,X      ; [bomb_old_y $6B4F+X] ← A
$6A5A  18        CLC              ; 清进位 C
$6A5B  79 91 6B  ADC $6B91,Y      ; A ← A + [bomb_dy $6B91+Y] + C
$6A5E  9D 57 6B  STA $6B57,X      ; [bomb_y $6B57+X] ← A
$6A61  C9 9B     CMP #$9B         ; 比较 A 与 #$9B
$6A63  90 19     BCC $6A7E        ; 若 C=0 则跳转 UpdateBombs_Next
$6A65  A4 81     LDY $81          ; Y ← [$0081]
$6A67  D0 04     BNE $6A6D        ; 若 Z=0 则跳转 UpdateBombs_HitGun
$6A69  C9 AC     CMP #$AC         ; 比较 A 与 #$AC
$6A6B  90 11     BCC $6A7E        ; 若 C=0 则跳转 UpdateBombs_Next
UpdateBombs_HitGun:
$6A6D  A9 00     LDA #$00         ; A ← #$00
$6A6F  9D 51 6B  STA $6B51,X      ; [bomb_status $6B51+X] ← A
$6A72  A6 76     LDX $76          ; X ← [$0076]
$6A74  20 2F 6B  JSR $6B2F        ; 调用 add_bomb_shrapnel
$6A77  A9 FF     LDA #$FF         ; A ← #$FF
$6A79  8D E8 42  STA $42E8        ; [gun_destroy_timer $42E8] ← A
$6A7C  A6 76     LDX $76          ; X ← [$0076]
UpdateBombs_Next:
$6A7E  E8        INX              ; X ← X+1
$6A7F  E0 02     CPX #$02         ; 比较 X 与 #$02
$6A81  B0 03     BCS $6A86        ; 若 C=1 则跳转 UpdateBombs_Return
$6A83  4C DD 69  JMP $69DD        ; 跳转 UpdateBombs_Loop
UpdateBombs_Return:
$6A86  60        RTS              ; 返回

; ── $6A87  draw_bomb  [bomb] ──
; XOR draw bomb bitmap and test shell collisions.

draw_bomb:
$6A87  A9 04     LDA #$04         ; A ← #$04
$6A89  85 79     STA $79          ; [$0079] ← A
$6A8B  BD C7 6B  LDA $6BC7,X      ; A ← [bomb_offsets $6BC7+X]
$6A8E  85 78     STA $78          ; [$0078] ← A
DrawBomb_Loop_6A90:
$6A90  A6 77     LDX $77          ; X ← [$0077]
$6A92  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$6A95  85 7D     STA $7D          ; [$007D] ← A
$6A97  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$6A9A  85 7E     STA $7E          ; [$007E] ← A
$6A9C  E6 77     INC $77          ; [$0077] ← [$0077]+1
$6A9E  A6 78     LDX $78          ; X ← [$0078]
$6AA0  BD CE 6B  LDA $6BCE,X      ; A ← [bomb_images $6BCE+X]
$6AA3  51 7D     EOR ($7D),Y      ; A ← A ^ [($7D)+Y]
$6AA5  91 7D     STA ($7D),Y      ; [($7D)+Y] ← A
$6AA7  DD CE 6B  CMP $6BCE,X      ; 比较 A 与 [bomb_images $6BCE+X]
$6AAA  F0 03     BEQ $6AAF        ; 若 Z=1 则跳转 DrawBomb_NoColl1
$6AAC  20 C9 6A  JSR $6AC9        ; 调用 DrawBomb_CheckColl1
DrawBomb_NoColl1:
$6AAF  C8        INY              ; Y ← Y+1
$6AB0  BD CF 6B  LDA $6BCF,X      ; A ← [$6BCF+X]
$6AB3  51 7D     EOR ($7D),Y      ; A ← A ^ [($7D)+Y]
$6AB5  91 7D     STA ($7D),Y      ; [($7D)+Y] ← A
$6AB7  DD CF 6B  CMP $6BCF,X      ; 比较 A 与 [$6BCF+X]
$6ABA  F0 03     BEQ $6ABF        ; 若 Z=1 则跳转 DrawBomb_NoColl2
$6ABC  20 CF 6A  JSR $6ACF        ; 调用 DrawBomb_CheckColl2
DrawBomb_NoColl2:
$6ABF  88        DEY              ; Y ← Y-1
$6AC0  E8        INX              ; X ← X+1
$6AC1  E8        INX              ; X ← X+1
$6AC2  86 78     STX $78          ; [$0078] ← X
$6AC4  C6 79     DEC $79          ; [$0079] ← [$0079]-1
$6AC6  D0 C8     BNE $6A90        ; 若 Z=0 则跳转 DrawBomb_Loop_6A90
$6AC8  60        RTS              ; 返回
DrawBomb_CheckColl1:
$6AC9  BD CE 6B  LDA $6BCE,X      ; A ← [bomb_images $6BCE+X]
$6ACC  4C D2 6A  JMP $6AD2        ; 跳转 DrawBomb_CheckComm
DrawBomb_CheckColl2:
$6ACF  BD CF 6B  LDA $6BCF,X      ; A ← [$6BCF+X]
DrawBomb_CheckComm:
$6AD2  85 7C     STA $7C          ; [$007C] ← A
$6AD4  A5 7F     LDA $7F          ; A ← [$007F]
$6AD6  F0 44     BEQ $6B1C        ; 若 Z=1 则跳转 DrawBomb_Return
$6AD8  A9 01     LDA #$01         ; A ← #$01
$6ADA  85 81     STA $81          ; [$0081] ← A
$6ADC  86 7A     STX $7A          ; [$007A] ← X
$6ADE  84 7B     STY $7B          ; [$007B] ← Y
$6AE0  A2 00     LDX #$00         ; X ← #$00
DrawBomb_Loop_6AE2:
$6AE2  BC F5 42  LDY $42F5,X      ; Y ← [$42F5+X]
$6AE5  F0 28     BEQ $6B0F        ; 若 Z=1 则跳转 DrawBomb_NextShell
$6AE7  BC F8 42  LDY $42F8,X      ; Y ← [shell_y_hi $42F8+X]
$6AEA  C4 77     CPY $77          ; 比较 Y 与 [$0077]
$6AEC  D0 21     BNE $6B0F        ; 若 Z=0 则跳转 DrawBomb_NextShell
$6AEE  BC F6 42  LDY $42F6,X      ; Y ← [shell_x_hi $42F6+X]
$6AF1  B9 DE 4E  LDA $4EDE,Y      ; A ← [xc_to_byte $4EDE+Y]
$6AF4  C5 7B     CMP $7B          ; 比较 A 与 [$007B]
$6AF6  D0 17     BNE $6B0F        ; 若 Z=0 则跳转 DrawBomb_NextShell
$6AF8  B9 F6 4F  LDA $4FF6,Y      ; A ← [xc_to_pixel $4FF6+Y]
$6AFB  25 7C     AND $7C          ; A ← A & [$007C]
$6AFD  F0 10     BEQ $6B0F        ; 若 Z=1 则跳转 DrawBomb_NextShell
$6AFF  A9 00     LDA #$00         ; A ← #$00
$6B01  9D 1D 43  STA $431D,X      ; [$431D+X] ← A
$6B04  A6 76     LDX $76          ; X ← [$0076]
$6B06  9D 51 6B  STA $6B51,X      ; [bomb_status $6B51+X] ← A
$6B09  20 1D 6B  JSR $6B1D        ; 调用 bomb_shot_fx
$6B0C  4C 18 6B  JMP $6B18        ; 跳转 DrawBomb_Bail
DrawBomb_NextShell:
$6B0F  8A        TXA              ; A ← X
$6B10  18        CLC              ; 清进位 C
$6B11  69 05     ADC #$05         ; A ← A + #$05 + C
$6B13  AA        TAX              ; X ← A
$6B14  E0 28     CPX #$28         ; 比较 X 与 #$28
$6B16  90 CA     BCC $6AE2        ; 若 C=0 则跳转 DrawBomb_Loop_6AE2
DrawBomb_Bail:
$6B18  A4 7B     LDY $7B          ; Y ← [$007B]
$6B1A  A6 7A     LDX $7A          ; X ← [$007A]
DrawBomb_Return:
$6B1C  60        RTS              ; 返回

; ── $6B1D  bomb_shot_fx  [bomb] ──
; Bomb destruction shrapnel, sound and score (hand-written JS).

bomb_shot_fx:
$6B1D  20 2F 6B  JSR $6B2F        ; 调用 add_bomb_shrapnel
$6B20  A9 06     LDA #$06         ; A ← #$06
$6B22  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
$6B25  A9 19     LDA #$19         ; A ← #$19
$6B27  A2 00     LDX #$00         ; X ← #$00
$6B29  8E D6 6C  STX $6CD6        ; [sound_event_ctr $6CD6] ← X
$6B2C  4C B8 5B  JMP $5BB8        ; 跳转 increase_score

; ── $6B2F  add_bomb_shrapnel  [bomb] ──
; Spawn bomb debris at the bomb position (hand-written JS).

add_bomb_shrapnel:
$6B2F  A9 03     LDA #$03         ; A ← #$03
$6B31  48        PHA              ; 压栈 A
$6B32  BD 55 6B  LDA $6B55,X      ; A ← [bomb_x_hi $6B55+X]
$6B35  48        PHA              ; 压栈 A
$6B36  BD 53 6B  LDA $6B53,X      ; A ← [bomb_x_lo $6B53+X]
$6B39  18        CLC              ; 清进位 C
$6B3A  69 03     ADC #$03         ; A ← A + #$03 + C
$6B3C  48        PHA              ; 压栈 A
$6B3D  BD 57 6B  LDA $6B57,X      ; A ← [bomb_y $6B57+X]
$6B40  48        PHA              ; 压栈 A
$6B41  A9 00     LDA #$00         ; A ← #$00
$6B43  48        PHA              ; 压栈 A
$6B44  48        PHA              ; 压栈 A
$6B45  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$6B48  60        RTS              ; 返回

bomb_old_status:
$6B49  00 00                    .byte $00,$00 ; 炸弹旧状态数组（2 槽）

bomb_old_x_lo:
$6B4B  00 00                    .byte $00,$00 ; bomb_old_x_lo

bomb_old_x_hi:
$6B4D  00 00                    .byte $00,$00 ; bomb_old_x_hi

bomb_old_y:
$6B4F  00 00                    .byte $00,$00 ; bomb_old_y

bomb_status:
$6B51  00 00                    .byte $00,$00 ; 炸弹状态数组

bomb_x_lo:
$6B53  00 00                    .byte $00,$00 ; 炸弹 X 低字节数组

bomb_x_hi:
$6B55  00 00                    .byte $00,$00 ; 炸弹 X 高字节数组

bomb_y:
$6B57  00 00                    .byte $00,$00 ; 炸弹 Y 数组

bomb_vel_idx:
$6B59  00 00                    .byte $00,$00 ; 炸弹速度索引

bomb_dx:
$6B5B  03 02 03 03 03 03 02 03  .byte $03,$02,$03,$03,$03,$03,$02,$03 ; 炸弹 X 速度
$6B63  02 03 02 02 03 02 02 02  .byte $02,$03,$02,$02,$03,$02,$02,$02
$6B6B  02 02 02 02 01 02 02 01  .byte $02,$02,$02,$02,$01,$02,$02,$01
$6B73  02 01 02 01 01 01 01 02  .byte $02,$01,$02,$01,$01,$01,$01,$02
$6B7B  01 00 01 01 01 01 00 01  .byte $01,$00,$01,$01,$01,$01,$00,$01
$6B83  00 01 00 00 01 00 00 00  .byte $00,$01,$00,$00,$01,$00,$00,$00
$6B8B  00 00 00 00 00 00        .byte $00,$00,$00,$00,$00,$00

bomb_dy:
$6B91  01 01 01 01 01 02 01 02  .byte $01,$01,$01,$01,$01,$02,$01,$02 ; 炸弹 Y 速度
$6B99  02 01 02 02 02 02 03 02  .byte $02,$01,$02,$02,$02,$02,$03,$02
$6BA1  02 03 02 03 03 03 03 03  .byte $02,$03,$02,$03,$03,$03,$03,$03
$6BA9  03 03 03 04 03 04 03 04  .byte $03,$03,$03,$04,$03,$04,$03,$04
$6BB1  04 04 04 04 04 04 04 05  .byte $04,$04,$04,$04,$04,$04,$04,$05
$6BB9  04 05 05 04 05 05 05 05  .byte $04,$05,$05,$04,$05,$05,$05,$05
$6BC1  05 05 05 05 05 05        .byte $05,$05,$05,$05,$05,$05

bomb_offsets:
$6BC7  00 08 10 18 20 28 30     .byte $00,$08,$10,$18,$20,$28,$30 ; 炸弹位图偏移表

bomb_images:
$6BCE  B8 80 FC 80 FC 80 B8 80  .byte $B8,$80,$FC,$80,$FC,$80,$B8,$80 ; 炸弹位图地址表
$6BD6  F0 80 F8 81 F8 81 F0 80  .byte $F0,$80,$F8,$81,$F8,$81,$F0,$80
$6BDE  E0 81 F0 83 F0 83 E0 81  .byte $E0,$81,$F0,$83,$F0,$83,$E0,$81
$6BE6  C0 83 E0 87 E0 87 C0 83  .byte $C0,$83,$E0,$87,$E0,$87,$C0,$83
$6BEE  80 87 C0 8F C0 8F 80 87  .byte $80,$87,$C0,$8F,$C0,$8F,$80,$87
$6BF6  80 8E 80 9F 80 9F 80 8E  .byte $80,$8E,$80,$9F,$80,$9F,$80,$8E
$6BFE  80 9C 80 BE 80 BE 80 9C  .byte $80,$9C,$80,$BE,$80,$BE,$80,$9C

; ── $6C06  explode_gun  [sound] ──
; Reset gun angle, erase base once, spawn explosion shrapnel (hand-written JS).

explode_gun:
$6C06  A2 00     LDX #$00         ; X ← #$00
$6C08  8E EA 42  STX $42EA        ; [cur_gun_angle $42EA] ← X
$6C0B  20 24 46  JSR $4624        ; 调用 redraw_gun
$6C0E  AD 5B 6C  LDA $6C5B        ; A ← [$6C5B]
$6C11  D0 08     BNE $6C1B        ; 若 Z=0 则跳转 ExplodeGun_SkipBaseErase
$6C13  20 31 6C  JSR $6C31        ; 调用 draw_gun_base
$6C16  A9 01     LDA #$01         ; A ← #$01
$6C18  8D 5B 6C  STA $6C5B        ; [$6C5B] ← A
ExplodeGun_SkipBaseErase:
$6C1B  A9 04     LDA #$04         ; A ← #$04
$6C1D  48        PHA              ; 压栈 A
$6C1E  A9 12     LDA #$12         ; A ← #$12
$6C20  48        PHA              ; 压栈 A
$6C21  A9 02     LDA #$02         ; A ← #$02
$6C23  48        PHA              ; 压栈 A
$6C24  A9 A4     LDA #$A4         ; A ← #$A4
$6C26  48        PHA              ; 压栈 A
$6C27  A9 00     LDA #$00         ; A ← #$00
$6C29  48        PHA              ; 压栈 A
$6C2A  A9 FC     LDA #$FC         ; A ← #$FC
$6C2C  48        PHA              ; 压栈 A
$6C2D  20 0E 51  JSR $510E        ; 调用 add_shrapnel
$6C30  60        RTS              ; 返回

; ── $6C31  draw_gun_base  [sound] ──
; XOR the static gun-base bitmap (hand-written JS).

draw_gun_base:
$6C31  A2 AE     LDX #$AE         ; X ← #$AE
$6C33  A0 12     LDY #$12         ; Y ← #$12
DrawGunBase_Loop:
$6C35  BD 5E 4D  LDA $4D5E,X      ; A ← [hires_addr_hi $4D5E+X]
$6C38  85 75     STA $75          ; [$0075] ← A
$6C3A  BD 1E 4E  LDA $4E1E,X      ; A ← [hires_addr_lo $4E1E+X]
$6C3D  85 74     STA $74          ; [$0074] ← A
$6C3F  A9 AA     LDA #$AA         ; A ← #$AA
$6C41  51 74     EOR ($74),Y      ; A ← A ^ [($74)+Y]
$6C43  91 74     STA ($74),Y      ; [($74)+Y] ← A
$6C45  C8        INY              ; Y ← Y+1
$6C46  A9 D5     LDA #$D5         ; A ← #$D5
$6C48  51 74     EOR ($74),Y      ; A ← A ^ [($74)+Y]
$6C4A  91 74     STA ($74),Y      ; [($74)+Y] ← A
$6C4C  C8        INY              ; Y ← Y+1
$6C4D  A9 80     LDA #$80         ; A ← #$80
$6C4F  51 74     EOR ($74),Y      ; A ← A ^ [($74)+Y]
$6C51  91 74     STA ($74),Y      ; [($74)+Y] ← A
$6C53  88        DEY              ; Y ← Y-1
$6C54  88        DEY              ; Y ← Y-1
$6C55  CA        DEX              ; X ← X-1
$6C56  E0 A9     CPX #$A9         ; 比较 X 与 #$A9
$6C58  B0 DB     BCS $6C35        ; 若 C=1 则跳转 DrawGunBase_Loop
$6C5A  60        RTS              ; 返回
$6C5B  00                       .byte $00

; ── $6C5C  make_sounds  [sound] ──
; Advance sound event and toggle speaker with per-event delay (hand-written JS).

make_sounds:
$6C5C  08        PHP              ; 压栈 P
$6C5D  48        PHA              ; 压栈 A
$6C5E  8A        TXA              ; A ← X
$6C5F  48        PHA              ; 压栈 A
$6C60  98        TYA              ; A ← Y
$6C61  48        PHA              ; 压栈 A
$6C62  A9 00     LDA #$00         ; A ← #$00
$6C64  85 79     STA $79          ; [$0079] ← A
$6C66  A9 08     LDA #$08         ; A ← #$08
$6C68  85 76     STA $76          ; [$0076] ← A
$6C6A  AD D7 6C  LDA $6CD7        ; A ← [$6CD7]
$6C6D  F0 0F     BEQ $6C7E        ; 若 Z=1 则跳转 MakeSounds_NoBombs
$6C6F  AD D5 6C  LDA $6CD5        ; A ← [sound_event_num $6CD5]
$6C72  C9 06     CMP #$06         ; 比较 A 与 #$06
$6C74  F0 17     BEQ $6C8D        ; 若 Z=1 则跳转 MakeSounds_GotEvent
$6C76  A9 05     LDA #$05         ; A ← #$05
$6C78  85 79     STA $79          ; [$0079] ← A
$6C7A  85 76     STA $76          ; [$0076] ← A
$6C7C  D0 3A     BNE $6CB8        ; 若 Z=0 则跳转 MakeSounds_PlaySound
MakeSounds_NoBombs:
$6C7E  AD D5 6C  LDA $6CD5        ; A ← [sound_event_num $6CD5]
$6C81  10 0A     BPL $6C8D        ; 若 N=0 则跳转 MakeSounds_GotEvent
$6C83  AD D5 42  LDA $42D5        ; A ← [$42D5]
$6C86  F0 30     BEQ $6CB8        ; 若 Z=1 则跳转 MakeSounds_PlaySound
$6C88  A9 09     LDA #$09         ; A ← #$09
$6C8A  8D D5 6C  STA $6CD5        ; [sound_event_num $6CD5] ← A
MakeSounds_GotEvent:
$6C8D  AD D6 6C  LDA $6CD6        ; A ← [sound_event_ctr $6CD6]
$6C90  29 0F     AND #$0F         ; A ← A & #$0F
$6C92  A8        TAY              ; Y ← A
$6C93  AD D5 6C  LDA $6CD5        ; A ← [sound_event_num $6CD5]
$6C96  EE D6 6C  INC $6CD6        ; [sound_event_ctr $6CD6] ← [sound_event_ctr $6CD6]+1
$6C99  C0 0F     CPY #$0F         ; 比较 Y 与 #$0F
$6C9B  D0 09     BNE $6CA6        ; 若 Z=0 则跳转 MakeSounds_NotDone
$6C9D  A2 FF     LDX #$FF         ; X ← #$FF
$6C9F  8E D5 6C  STX $6CD5        ; [sound_event_num $6CD5] ← X
$6CA2  E8        INX              ; X ← X+1
$6CA3  8E D6 6C  STX $6CD6        ; [sound_event_ctr $6CD6] ← X
MakeSounds_NotDone:
$6CA6  0A        ASL A            ; A ← 左移一位
$6CA7  AA        TAX              ; X ← A
$6CA8  BD 78 6D  LDA $6D78,X      ; A ← [sound_addrs $6D78+X]
$6CAB  85 77     STA $77          ; [$0077] ← A
$6CAD  BD 79 6D  LDA $6D79,X      ; A ← [$6D79+X]
$6CB0  85 78     STA $78          ; [$0078] ← A
$6CB2  B1 77     LDA ($77),Y      ; A ← [($77)+Y]
$6CB4  85 79     STA $79          ; [$0079] ← A
$6CB6  85 76     STA $76          ; [$0076] ← A
MakeSounds_PlaySound:
$6CB8  A2 09     LDX #$09         ; X ← #$09
MakeSounds_SoundLoop:
$6CBA  A5 79     LDA $79          ; A ← [$0079]
$6CBC  F0 03     BEQ $6CC1        ; 若 Z=1 则跳转 MakeSounds_NoClick
$6CBE  AD 30 C0  LDA $C030        ; A ← [$C030]  [SPKR 扬声器翻转]
MakeSounds_NoClick:
$6CC1  A4 76     LDY $76          ; Y ← [$0076]
MakeSounds_DelayLoop:
$6CC3  EA        NOP              ; 空操作
$6CC4  EA        NOP              ; 空操作
$6CC5  EA        NOP              ; 空操作
$6CC6  EA        NOP              ; 空操作
$6CC7  EA        NOP              ; 空操作
$6CC8  88        DEY              ; Y ← Y-1
$6CC9  10 F8     BPL $6CC3        ; 若 N=0 则跳转 MakeSounds_DelayLoop
$6CCB  CA        DEX              ; X ← X-1
$6CCC  D0 EC     BNE $6CBA        ; 若 Z=0 则跳转 MakeSounds_SoundLoop
$6CCE  68        PLA              ; 出栈 → A
$6CCF  A8        TAY              ; Y ← A
$6CD0  68        PLA              ; 出栈 → A
$6CD1  AA        TAX              ; X ← A
$6CD2  68        PLA              ; 出栈 → A
$6CD3  28        PLP              ; 出栈 → P
$6CD4  60        RTS              ; 返回

sound_event_num:
$6CD5  FF                       .byte $FF ; 当前音效事件号

sound_event_ctr:
$6CD6  00 00                    .byte $00,$00 ; 当前音效剩余计数

sound0:
$6CD8  08 08 08 08 0C 0C 0C 04  .byte $08,$08,$08,$08,$0C,$0C,$0C,$04 ; 音效 0 数据
$6CE0  04 08 08 08 08 0C 0C 0C  .byte $04,$08,$08,$08,$08,$0C,$0C,$0C

sound1:
$6CE8  01 01 02 03 04 05 06 07  .byte $01,$01,$02,$03,$04,$05,$06,$07 ; 音效 1 数据
$6CF0  08 09 0A 0B 0C 0D 0E 0F  .byte $08,$09,$0A,$0B,$0C,$0D,$0E,$0F

sound2:
$6CF8  08 08 08 08 00 00 08 08  .byte $08,$08,$08,$08,$00,$00,$08,$08 ; 音效 2 数据
$6D00  08 0A 0A 0A 0C 0D 0E 0F  .byte $08,$0A,$0A,$0A,$0C,$0D,$0E,$0F

sound3:
$6D08  08 08 08 08 08 08 08 08  .byte $08,$08,$08,$08,$08,$08,$08,$08 ; 音效 3 数据
$6D10  01 02 03 04 05 06 07 08  .byte $01,$02,$03,$04,$05,$06,$07,$08

sound4:
$6D18  01 01 04 07 0A 01 01 04  .byte $01,$01,$04,$07,$0A,$01,$01,$04 ; 音效 4 数据
$6D20  07 0A 01 01 04 07 0A 0A  .byte $07,$0A,$01,$01,$04,$07,$0A,$0A

sound5:
$6D28  01 01 02 02 02 02 03 03  .byte $01,$01,$02,$02,$02,$02,$03,$03 ; 音效 5 数据
$6D30  03 03 02 02 02 02 01 01  .byte $03,$03,$02,$02,$02,$02,$01,$01

sound6:
$6D38  01 06 0A 04 0F 0C 07 0E  .byte $01,$06,$0A,$04,$0F,$0C,$07,$0E ; 音效 6 数据
$6D40  02 03 08 05 0B 0D 09 01  .byte $02,$03,$08,$05,$0B,$0D,$09,$01

sound7:
$6D48  0F 0D 0B 09 07 05 03 01  .byte $0F,$0D,$0B,$09,$07,$05,$03,$01 ; 音效 7 数据
$6D50  01 03 05 07 09 0B 0D 0F  .byte $01,$03,$05,$07,$09,$0B,$0D,$0F

sound8:
$6D58  0F 0F 0F 0F 0A 0A 0A 0A  .byte $0F,$0F,$0F,$0F,$0A,$0A,$0A,$0A ; 音效 8 数据
$6D60  0D 0D 0D 0D 08 08 08 08  .byte $0D,$0D,$0D,$0D,$08,$08,$08,$08

sound9:
$6D68  01 01 00 04 04 00 01 01  .byte $01,$01,$00,$04,$04,$00,$01,$01 ; 音效 9 数据
$6D70  01 00 02 02 00 01 01 00  .byte $01,$00,$02,$02,$00,$01,$01,$00

sound_addrs:
$6D78  D8 6C E8 6C F8 6C 08 6D  .byte $D8,$6C,$E8,$6C,$F8,$6C,$08,$6D ; 音效事件 → 延迟/音高表  "Xlhlxl"
$6D80  18 6D 28 6D 38 6D 48 6D  .byte $18,$6D,$28,$6D,$38,$6D,$48,$6D ; "m(m8mHm"
$6D88  58 6D 68 6D              .byte $58,$6D,$68,$6D ; "Xmhm"

; ── $6D8C  print_title  [text] ──
; Clear the text page and print title, score, high score and instructions (hand-written JS).

print_title:
$6D8C  A2 2E     LDX #$2E         ; X ← #$2E
sound_addrs_ClearLoop:
$6D8E  BD A3 71  LDA $71A3,X      ; A ← [text_line_addrs $71A3+X]
$6D91  85 76     STA $76          ; [$0076] ← A
$6D93  BD A4 71  LDA $71A4,X      ; A ← [$71A4+X]
$6D96  85 77     STA $77          ; [$0077] ← A
$6D98  A9 A0     LDA #$A0         ; A ← #$A0
$6D9A  A0 27     LDY #$27         ; Y ← #$27
sound_addrs_LineLoop:
$6D9C  91 76     STA ($76),Y      ; [($76)+Y] ← A
$6D9E  88        DEY              ; Y ← Y-1
$6D9F  10 FB     BPL $6D9C        ; 若 N=0 则跳转 sound_addrs_LineLoop
$6DA1  CA        DEX              ; X ← X-1
$6DA2  CA        DEX              ; X ← X-1
$6DA3  10 E9     BPL $6D8E        ; 若 N=0 则跳转 sound_addrs_ClearLoop
$6DA5  A2 06     LDX #$06         ; X ← #$06
$6DA7  A0 00     LDY #$00         ; Y ← #$00
$6DA9  20 66 71  JSR $7166        ; 调用 print_string
$6DAC  2A 2A 2A 2A 2A 2A 2A 2A  .byte $2A,$2A,$2A,$2A,$2A,$2A,$2A,$2A ; "********"
$6DB4  2A 2A 53 41 42 4F 54 41  .byte $2A,$2A,$53,$41,$42,$4F,$54,$41 ; "**SABOTA"
$6DBC  47 45 2A 2A 2A 2A 2A 2A  .byte $47,$45,$2A,$2A,$2A,$2A,$2A,$2A ; "GE******"
$6DC4  2A 2A 2A 2A 00           .byte $2A,$2A,$2A,$2A,$00 ; "****"
$6DC9  A2 06     LDX #$06         ; X ← #$06
$6DCB  A0 01     LDY #$01         ; Y ← #$01
$6DCD  20 66 71  JSR $7166        ; 调用 print_string
$6DD0  2A 2A 2A 2A 2A 2A 2A 42  .byte $2A,$2A,$2A,$2A,$2A,$2A,$2A,$42 ; "*******B"
$6DD8  59 2A 2A 4D 41 52 4B 2A  .byte $59,$2A,$2A,$4D,$41,$52,$4B,$2A ; "Y**MARK*"
$6DE0  41 4C 4C 45 4E 2A 2A 2A  .byte $41,$4C,$4C,$45,$4E,$2A,$2A,$2A ; "ALLEN***"
$6DE8  2A 2A 2A 2A 00           .byte $2A,$2A,$2A,$2A,$00 ; "****"
$6DED  A2 05     LDX #$05         ; X ← #$05
$6DEF  A0 03     LDY #$03         ; Y ← #$03
$6DF1  20 66 71  JSR $7166        ; 调用 print_string
$6DF4  53 43 4F 52 45 3A 00     .byte $53,$43,$4F,$52,$45,$3A,$00 ; "SCORE:"
$6DFB  AD EC 42  LDA $42EC        ; A ← [$42EC]
$6DFE  85 7D     STA $7D          ; [$007D] ← A
$6E00  AD EB 42  LDA $42EB        ; A ← [cur_score $42EB]
$6E03  85 7C     STA $7C          ; [$007C] ← A
$6E05  20 31 71  JSR $7131        ; 调用 print_dec16
$6E08  A2 15     LDX #$15         ; X ← #$15
$6E0A  A0 03     LDY #$03         ; Y ← #$03
$6E0C  20 66 71  JSR $7166        ; 调用 print_string
$6E0F  48 49 47 48 20 53 43 4F  .byte $48,$49,$47,$48,$20,$53,$43,$4F ; "HIGH SCO"
$6E17  52 45 3A 00              .byte $52,$45,$3A,$00
$6E1B  AD E7 42  LDA $42E7        ; A ← [$42E7]
$6E1E  85 7D     STA $7D          ; [$007D] ← A
$6E20  AD E6 42  LDA $42E6        ; A ← [high_score $42E6]
$6E23  85 7C     STA $7C          ; [$007C] ← A
$6E25  20 31 71  JSR $7131        ; 调用 print_dec16
$6E28  A2 00     LDX #$00         ; X ← #$00
$6E2A  A0 05     LDY #$05         ; Y ← #$05
$6E2C  20 66 71  JSR $7166        ; 调用 print_string
$6E2F  54 48 45 20 4F 42 4A 45  .byte $54,$48,$45,$20,$4F,$42,$4A,$45 ; "THE OBJE"
$6E37  43 54 20 4F 46 20 20 53  .byte $43,$54,$20,$4F,$46,$20,$20,$53 ; "CT OF  S"
$6E3F  41 42 4F 54 41 47 45 20  .byte $41,$42,$4F,$54,$41,$47,$45,$20 ; "ABOTAGE"
$6E47  20 49 53 20 20 54 4F 20  .byte $20,$49,$53,$20,$20,$54,$4F,$20 ; " IS  TO"
$6E4F  53 43 4F 52 45 20 41 53  .byte $53,$43,$4F,$52,$45,$20,$41,$53 ; "SCORE AS"
$6E57  00                       .byte $00
$6E58  A2 00     LDX #$00         ; X ← #$00
$6E5A  A0 06     LDY #$06         ; Y ← #$06
$6E5C  20 66 71  JSR $7166        ; 调用 print_string
$6E5F  4D 41 4E 59 20 50 4F 49  .byte $4D,$41,$4E,$59,$20,$50,$4F,$49 ; "MANY POI"
$6E67  4E 54 53 20 41 53 20 50  .byte $4E,$54,$53,$20,$41,$53,$20,$50 ; "NTS AS P"
$6E6F  4F 53 53 49 42 4C 45 20  .byte $4F,$53,$53,$49,$42,$4C,$45,$20 ; "OSSIBLE"
$6E77  42 45 46 4F 52 45 20 54  .byte $42,$45,$46,$4F,$52,$45,$20,$54 ; "BEFORE T"
$6E7F  48 45 20 45 4E 45 4D 59  .byte $48,$45,$20,$45,$4E,$45,$4D,$59 ; "HE ENEMY"
$6E87  00                       .byte $00
$6E88  A2 00     LDX #$00         ; X ← #$00
$6E8A  A0 07     LDY #$07         ; Y ← #$07
$6E8C  20 66 71  JSR $7166        ; 调用 print_string
$6E8F  44 45 53 54 52 4F 59 53  .byte $44,$45,$53,$54,$52,$4F,$59,$53 ; "DESTROYS"
$6E97  20 59 4F 55 52 20 47 55  .byte $20,$59,$4F,$55,$52,$20,$47,$55 ; " YOUR GU"
$6E9F  4E 20 20 45 4D 50 4C 41  .byte $4E,$20,$20,$45,$4D,$50,$4C,$41 ; "N  EMPLA"
$6EA7  43 45 4D 45 4E 54 2E 20  .byte $43,$45,$4D,$45,$4E,$54,$2E,$20 ; "CEMENT."
$6EAF  59 4F 55 52 20 47 55 4E  .byte $59,$4F,$55,$52,$20,$47,$55,$4E ; "YOUR GUN"
$6EB7  00                       .byte $00
$6EB8  A2 00     LDX #$00         ; X ← #$00
$6EBA  A0 08     LDY #$08         ; Y ← #$08
$6EBC  20 66 71  JSR $7166        ; 调用 print_string
$6EBF  4D 41 59 20 42 45 20 44  .byte $4D,$41,$59,$20,$42,$45,$20,$44 ; "MAY BE D"
$6EC7  45 53 54 4F 59 45 44 20  .byte $45,$53,$54,$4F,$59,$45,$44,$20 ; "ESTOYED"
$6ECF  45 49 54 48 45 52 20 20  .byte $45,$49,$54,$48,$45,$52,$20,$20 ; "EITHER"
$6ED7  42 59 20 41 20 48 49 54  .byte $42,$59,$20,$41,$20,$48,$49,$54 ; "BY A HIT"
$6EDF  20 46 52 4F 4D 20 41 4E  .byte $20,$46,$52,$4F,$4D,$20,$41,$4E ; " FROM AN"
$6EE7  00                       .byte $00
$6EE8  A2 00     LDX #$00         ; X ← #$00
$6EEA  A0 09     LDY #$09         ; Y ← #$09
$6EEC  20 66 71  JSR $7166        ; 调用 print_string
$6EEF  45 4E 45 4D 59 20 42 4F  .byte $45,$4E,$45,$4D,$59,$20,$42,$4F ; "ENEMY BO"
$6EF7  4D 42 20 20 4F 52 20 20  .byte $4D,$42,$20,$20,$4F,$52,$20,$20 ; "MB  OR"
$6EFF  42 59 20 20 53 41 42 4F  .byte $42,$59,$20,$20,$53,$41,$42,$4F ; "BY  SABO"
$6F07  54 41 47 45 20 57 48 45  .byte $54,$41,$47,$45,$20,$57,$48,$45 ; "TAGE WHE"
$6F0F  4E 20 45 4E 4F 55 47 48  .byte $4E,$20,$45,$4E,$4F,$55,$47,$48 ; "N ENOUGH"
$6F17  00                       .byte $00
$6F18  A2 00     LDX #$00         ; X ← #$00
$6F1A  A0 0A     LDY #$0A         ; Y ← #$0A
$6F1C  20 66 71  JSR $7166        ; 调用 print_string
$6F1F  50 41 52 41 54 52 4F 4F  .byte $50,$41,$52,$41,$54,$52,$4F,$4F ; "PARATROO"
$6F27  50 45 52 53 20 20 48 41  .byte $50,$45,$52,$53,$20,$20,$48,$41 ; "PERS  HA"
$6F2F  56 45 20 20 52 45 41 43  .byte $56,$45,$20,$20,$52,$45,$41,$43 ; "VE  REAC"
$6F37  48 45 44 20 54 48 45 20  .byte $48,$45,$44,$20,$54,$48,$45,$20 ; "HED THE"
$6F3F  20 47 52 4F 55 4E 44 2E  .byte $20,$47,$52,$4F,$55,$4E,$44,$2E ; " GROUND."
$6F47  00                       .byte $00
$6F48  A2 00     LDX #$00         ; X ← #$00
$6F4A  A0 0B     LDY #$0B         ; Y ← #$0B
$6F4C  20 66 71  JSR $7166        ; 调用 print_string
$6F4F  54 48 45 20 47 55 4E 20  .byte $54,$48,$45,$20,$47,$55,$4E,$20 ; "THE GUN"
$6F57  4D 41 59 20 42 45 20 43  .byte $4D,$41,$59,$20,$42,$45,$20,$43 ; "MAY BE C"
$6F5F  4F 4E 54 52 4F 4C 4C 45  .byte $4F,$4E,$54,$52,$4F,$4C,$4C,$45 ; "ONTROLLE"
$6F67  44 20 57 49 54 48 20 41  .byte $44,$20,$57,$49,$54,$48,$20,$41 ; "D WITH A"
$6F6F  20 20 50 41 44 44 4C 45  .byte $20,$20,$50,$41,$44,$44,$4C,$45 ; "  PADDLE"
$6F77  00                       .byte $00
$6F78  A2 00     LDX #$00         ; X ← #$00
$6F7A  A0 0C     LDY #$0C         ; Y ← #$0C
$6F7C  20 66 71  JSR $7166        ; 调用 print_string
$6F7F  4F 52 20 54 48 45 20 20  .byte $4F,$52,$20,$54,$48,$45,$20,$20 ; "OR THE"
$6F87  4B 45 59 42 4F 41 52 44  .byte $4B,$45,$59,$42,$4F,$41,$52,$44 ; "KEYBOARD"
$6F8F  2E 20 20 49 46 20 59 4F  .byte $2E,$20,$20,$49,$46,$20,$59,$4F ; ".  IF YO"
$6F97  55 20 41 52 45 20 20 55  .byte $55,$20,$41,$52,$45,$20,$20,$55 ; "U ARE  U"
$6F9F  53 49 4E 47 20 54 48 45  .byte $53,$49,$4E,$47,$20,$54,$48,$45 ; "SING THE"
$6FA7  00                       .byte $00
$6FA8  A2 00     LDX #$00         ; X ← #$00
$6FAA  A0 0D     LDY #$0D         ; Y ← #$0D
$6FAC  20 66 71  JSR $7166        ; 调用 print_string
$6FAF  4B 45 59 42 4F 41 52 44  .byte $4B,$45,$59,$42,$4F,$41,$52,$44 ; "KEYBOARD"
$6FB7  00                       .byte $00
$6FB8  A9 2C     LDA #$2C         ; A ← #$2C
$6FBA  20 9A 71  JSR $719A        ; 调用 output_char
$6FBD  A2 09     LDX #$09         ; X ← #$09
$6FBF  A0 0D     LDY #$0D         ; Y ← #$0D
$6FC1  20 66 71  JSR $7166        ; 调用 print_string
$6FC4  20 20 50 52 45 53 53 49  .byte $20,$20,$50,$52,$45,$53,$53,$49 ; "  PRESSI"
$6FCC  4E 47 20 20 27 44 27 20  .byte $4E,$47,$20,$20,$27,$44,$27,$20 ; "NG  'D'"
$6FD4  20 57 49 4C 4C 20 4D 4F  .byte $20,$57,$49,$4C,$4C,$20,$4D,$4F ; " WILL MO"
$6FDC  56 45 20 20 54 48 45 00  .byte $56,$45,$20,$20,$54,$48,$45,$00 ; "VE  THE"
$6FE4  A2 00     LDX #$00         ; X ← #$00
$6FE6  A0 0E     LDY #$0E         ; Y ← #$0E
$6FE8  20 66 71  JSR $7166        ; 调用 print_string
$6FEB  47 55 4E 20 43 4F 55 4E  .byte $47,$55,$4E,$20,$43,$4F,$55,$4E ; "GUN COUN"
$6FF3  54 45 52 2D 43 4C 4F 43  .byte $54,$45,$52,$2D,$43,$4C,$4F,$43 ; "TER-CLOC"
$6FFB  4B 57 49 53 45 20 41 4E  .byte $4B,$57,$49,$53,$45,$20,$41,$4E ; "KWISE AN"
$7003  44 20 20 27 46 27 20 57  .byte $44,$20,$20,$27,$46,$27,$20,$57 ; "D  'F' W"
$700B  49 4C 4C 20 4D 4F 56 45  .byte $49,$4C,$4C,$20,$4D,$4F,$56,$45 ; "ILL MOVE"
$7013  00                       .byte $00
$7014  A2 00     LDX #$00         ; X ← #$00
$7016  A0 0F     LDY #$0F         ; Y ← #$0F
$7018  20 66 71  JSR $7166        ; 调用 print_string
$701B  49 54 20 43 4C 4F 43 4B  .byte $49,$54,$20,$43,$4C,$4F,$43,$4B ; "IT CLOCK"
$7023  57 49 53 45 2E 20 20 41  .byte $57,$49,$53,$45,$2E,$20,$20,$41 ; "WISE.  A"
$702B  4E 59 20 4F 54 48 45 52  .byte $4E,$59,$20,$4F,$54,$48,$45,$52 ; "NY OTHER"
$7033  20 4B 45 59 20 57 49 4C  .byte $20,$4B,$45,$59,$20,$57,$49,$4C ; " KEY WIL"
$703B  4C 20 46 49 52 45 20 41  .byte $4C,$20,$46,$49,$52,$45,$20,$41 ; "L FIRE A"
$7043  00                       .byte $00
$7044  A2 00     LDX #$00         ; X ← #$00
$7046  A0 10     LDY #$10         ; Y ← #$10
$7048  20 66 71  JSR $7166        ; 调用 print_string
$704B  53 48 45 4C 4C 2E 20 20  .byte $53,$48,$45,$4C,$4C,$2E,$20,$20 ; "SHELL."
$7053  46 49 52 49 4E 47 20 41  .byte $46,$49,$52,$49,$4E,$47,$20,$41 ; "FIRING A"
$705B  20 53 48 45 4C 4C 20 20  .byte $20,$53,$48,$45,$4C,$4C,$20,$20 ; " SHELL"
$7063  43 4F 53 54 53 20 4F 4E  .byte $43,$4F,$53,$54,$53,$20,$4F,$4E ; "COSTS ON"
$706B  45 20 50 4F 49 4E 54 2E  .byte $45,$20,$50,$4F,$49,$4E,$54,$2E ; "E POINT."
$7073  00                       .byte $00
$7074  A2 0C     LDX #$0C         ; X ← #$0C
$7076  A0 11     LDY #$11         ; Y ← #$11
$7078  20 66 71  JSR $7166        ; 调用 print_string
$707B  54 41 52 47 45 54 20 20  .byte $54,$41,$52,$47,$45,$54,$20,$20 ; "TARGET"
$7083  20 20 50 4F 49 4E 54 53  .byte $20,$20,$50,$4F,$49,$4E,$54,$53 ; "  POINTS"
$708B  00                       .byte $00
$708C  A2 0C     LDX #$0C         ; X ← #$0C
$708E  A0 12     LDY #$12         ; Y ← #$12
$7090  20 66 71  JSR $7166        ; 调用 print_string
$7093  3D 3D 3D 3D 3D 3D 20 20  .byte $3D,$3D,$3D,$3D,$3D,$3D,$20,$20 ; "======"
$709B  20 20 3D 3D 3D 3D 3D 3D  .byte $20,$20,$3D,$3D,$3D,$3D,$3D,$3D ; "  ======"
$70A3  00                       .byte $00
$70A4  A2 0C     LDX #$0C         ; X ← #$0C
$70A6  A0 13     LDY #$13         ; Y ← #$13
$70A8  20 66 71  JSR $7166        ; 调用 print_string
$70AB  42 4F 4D 42 20 20 20 20  .byte $42,$4F,$4D,$42,$20,$20,$20,$20 ; "BOMB"
$70B3  20 20 20 20 20 20 32 35  .byte $20,$20,$20,$20,$20,$20,$32,$35
$70BB  00                       .byte $00
$70BC  A2 0C     LDX #$0C         ; X ← #$0C
$70BE  A0 14     LDY #$14         ; Y ← #$14
$70C0  20 66 71  JSR $7166        ; 调用 print_string
$70C3  48 45 4C 49 43 4F 50 54  .byte $48,$45,$4C,$49,$43,$4F,$50,$54 ; "HELICOPT"
$70CB  45 52 20 20 20 20 20 35  .byte $45,$52,$20,$20,$20,$20,$20,$35 ; "ER     5"
$70D3  00                       .byte $00
$70D4  A2 0C     LDX #$0C         ; X ← #$0C
$70D6  A0 15     LDY #$15         ; Y ← #$15
$70D8  20 66 71  JSR $7166        ; 调用 print_string
$70DB  4A 45 54 20 20 20 20 20  .byte $4A,$45,$54,$20,$20,$20,$20,$20
$70E3  20 20 20 20 20 20 20 35  .byte $20,$20,$20,$20,$20,$20,$20,$35
$70EB  00                       .byte $00
$70EC  A2 0C     LDX #$0C         ; X ← #$0C
$70EE  A0 16     LDY #$16         ; Y ← #$16
$70F0  20 66 71  JSR $7166        ; 调用 print_string
$70F3  50 41 52 41 54 52 4F 4F  .byte $50,$41,$52,$41,$54,$52,$4F,$4F ; "PARATROO"
$70FB  50 45 52 20 20 20 20 32  .byte $50,$45,$52,$20,$20,$20,$20,$32 ; "PER    2"
$7103  00                       .byte $00
$7104  A2 02     LDX #$02         ; X ← #$02
$7106  A0 17     LDY #$17         ; Y ← #$17
$7108  20 66 71  JSR $7166        ; 调用 print_string
$710B  44 4F 20 59 4F 55 20 57  .byte $44,$4F,$20,$59,$4F,$55,$20,$57 ; "DO YOU W"
$7113  41 4E 54 20 20 53 54 45  .byte $41,$4E,$54,$20,$20,$53,$54,$45 ; "ANT  STE"
$711B  45 52 41 42 4C 45 20 53  .byte $45,$52,$41,$42,$4C,$45,$20,$53 ; "ERABLE S"
$7123  48 45 4C 4C 53 20 28 59  .byte $48,$45,$4C,$4C,$53,$20,$28,$59 ; "HELLS (Y"
$712B  2F 4E 29 3F 00           .byte $2F,$4E,$29,$3F,$00 ; "/N)?"
$7130  60        RTS              ; 返回

; ── $7131  print_dec16  [text] ──
; Print the 16-bit value in $7C/$7D as four decimal digits (hand-written JS).

print_dec16:
$7131  A2 00     LDX #$00         ; X ← #$00
$7133  86 7E     STX $7E          ; [$007E] ← X
$7135  A5 7D     LDA $7D          ; A ← [$007D]
$7137  4A        LSR A            ; A ← 逻辑右移一位
$7138  4A        LSR A            ; A ← 逻辑右移一位
$7139  4A        LSR A            ; A ← 逻辑右移一位
$713A  4A        LSR A            ; A ← 逻辑右移一位
$713B  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$713E  A5 7D     LDA $7D          ; A ← [$007D]
$7140  29 0F     AND #$0F         ; A ← A & #$0F
$7142  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$7145  A5 7C     LDA $7C          ; A ← [$007C]
$7147  4A        LSR A            ; A ← 逻辑右移一位
$7148  4A        LSR A            ; A ← 逻辑右移一位
$7149  4A        LSR A            ; A ← 逻辑右移一位
$714A  4A        LSR A            ; A ← 逻辑右移一位
$714B  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$714E  A5 7C     LDA $7C          ; A ← [$007C]
$7150  29 0F     AND #$0F         ; A ← A & #$0F
$7152  4C 60 71  JMP $7160        ; 跳转 PrintDec16_PrintChar
PrintDec16_PrintMaybe:
$7155  A6 7E     LDX $7E          ; X ← [$007E]
$7157  D0 07     BNE $7160        ; 若 Z=0 则跳转 PrintDec16_PrintChar
$7159  85 7E     STA $7E          ; [$007E] ← A
$715B  C9 00     CMP #$00         ; 比较 A 与 #$00
$715D  D0 01     BNE $7160        ; 若 Z=0 则跳转 PrintDec16_PrintChar
$715F  60        RTS              ; 返回
PrintDec16_PrintChar:
$7160  18        CLC              ; 清进位 C
$7161  69 30     ADC #$30         ; A ← A + #$30 + C
$7163  4C 9A 71  JMP $719A        ; 跳转 output_char

; ── $7166  print_string  [text] ──
; Print a high-bit-terminated string through OutputChar (hand-written JS).

print_string:
$7166  20 8A 71  JSR $718A        ; 调用 set_text_ptr
$7169  68        PLA              ; 出栈 → A
$716A  85 7A     STA $7A          ; [$007A] ← A
$716C  68        PLA              ; 出栈 → A
$716D  85 7B     STA $7B          ; [$007B] ← A
PrintDec16_Loop:
$716F  E6 7A     INC $7A          ; [$007A] ← [$007A]+1
$7171  D0 02     BNE $7175        ; 若 Z=0 则跳转 PrintDec16_NoInc
$7173  E6 7B     INC $7B          ; [$007B] ← [$007B]+1
PrintDec16_NoInc:
$7175  A0 00     LDY #$00         ; Y ← #$00
$7177  B1 7A     LDA ($7A),Y      ; A ← [($7A)+Y]
$7179  F0 08     BEQ $7183        ; 若 Z=1 则跳转 PrintDec16_Bail
$717B  09 80     ORA #$80         ; A ← A | #$80
$717D  20 9A 71  JSR $719A        ; 调用 output_char
$7180  4C 6F 71  JMP $716F        ; 跳转 PrintDec16_Loop
PrintDec16_Bail:
$7183  A5 7B     LDA $7B          ; A ← [$007B]
$7185  48        PHA              ; 压栈 A
$7186  A5 7A     LDA $7A          ; A ← [$007A]
$7188  48        PHA              ; 压栈 A
$7189  60        RTS              ; 返回

; ── $718A  set_text_ptr  [text] ──
; Load a text-page row pointer from text_line_addrs (hand-written JS).

set_text_ptr:
$718A  86 78     STX $78          ; [$0078] ← X
$718C  98        TYA              ; A ← Y
$718D  0A        ASL A            ; A ← 左移一位
$718E  A8        TAY              ; Y ← A
$718F  B9 A3 71  LDA $71A3,Y      ; A ← [text_line_addrs $71A3+Y]
$7192  85 76     STA $76          ; [$0076] ← A
$7194  B9 A4 71  LDA $71A4,Y      ; A ← [$71A4+Y]
$7197  85 77     STA $77          ; [$0077] ← A
$7199  60        RTS              ; 返回

; ── $719A  output_char  [text] ──
; Store one high-bit-set character and advance the column (hand-written JS).

output_char:
$719A  A4 78     LDY $78          ; Y ← [$0078]
$719C  09 80     ORA #$80         ; A ← A | #$80
$719E  91 76     STA ($76),Y      ; [($76)+Y] ← A
$71A0  E6 78     INC $78          ; [$0078] ← [$0078]+1
$71A2  60        RTS              ; 返回

text_line_addrs:
$71A3  00 04 80 04 00 05 80 05  .byte $00,$04,$80,$04,$00,$05,$80,$05 ; 文本页 1 行地址表（24 行）
$71AB  00 06 80 06 00 07 80 07  .byte $00,$06,$80,$06,$00,$07,$80,$07
$71B3  28 04 A8 04 28 05 A8 05  .byte $28,$04,$A8,$04,$28,$05,$A8,$05
$71BB  28 06 A8 06 28 07 A8 07  .byte $28,$06,$A8,$06,$28,$07,$A8,$07
$71C3  50 04 D0 04 50 05 D0 05  .byte $50,$04,$D0,$04,$50,$05,$D0,$05
$71CB  50 06 D0 06 50 07 D0 07  .byte $50,$06,$D0,$06,$50,$07,$D0,$07

text_strings:
$71D3  00 20 57 49 4C 4C 20 4D  .byte $00,$20,$57,$49,$4C,$4C,$20,$4D ; 内嵌文本字符串（高位置 1 显示）  " WILL M"
$71DB  4F 56 45 20 20 54 48 45  .byte $4F,$56,$45,$20,$20,$54,$48,$45 ; "OVE  THE"
$71E3  00 A2 00 A0 0E 20 66 71  .byte $00,$A2,$00,$A0,$0E,$20,$66,$71
$71EB  47 55 4E 20 43 4F 55 4E  .byte $47,$55,$4E,$20,$43,$4F,$55,$4E ; "GUN COUN"
$71F3  54 45 52 2D 43 4C 4F 43  .byte $54,$45,$52,$2D,$43,$4C,$4F,$43 ; "TER-CLOC"
$71FB  4B 57 49 53 45 20 41 4E  .byte $4B,$57,$49,$53,$45,$20,$41,$4E ; "KWISE AN"
$7203  44 20 20 27 46 27 20 57  .byte $44,$20,$20,$27,$46,$27,$20,$57 ; "D  'F' W"
$720B  49 4C 4C 20 4D 4F 56 45  .byte $49,$4C,$4C,$20,$4D,$4F,$56,$45 ; "ILL MOVE"
$7213  00 A2 00 A0 0F 20 66 71  .byte $00,$A2,$00,$A0,$0F,$20,$66,$71
$721B  49 54 20 43 4C 4F 43 4B  .byte $49,$54,$20,$43,$4C,$4F,$43,$4B ; "IT CLOCK"
$7223  57 49 53 45 2E 20 20 41  .byte $57,$49,$53,$45,$2E,$20,$20,$41 ; "WISE.  A"
$722B  4E 59 20 4F 54 48 45 52  .byte $4E,$59,$20,$4F,$54,$48,$45,$52 ; "NY OTHER"
$7233  20 4B 45 59 20 57 49 4C  .byte $20,$4B,$45,$59,$20,$57,$49,$4C ; " KEY WIL"
$723B  4C 20 46 49 52 45 20 41  .byte $4C,$20,$46,$49,$52,$45,$20,$41 ; "L FIRE A"
$7243  00 A2 00 A0 10 20 66 71  .byte $00,$A2,$00,$A0,$10,$20,$66,$71
$724B  53 48 45 4C 4C 2E 20 20  .byte $53,$48,$45,$4C,$4C,$2E,$20,$20 ; "SHELL."
$7253  46 49 52 49 4E 47 20 41  .byte $46,$49,$52,$49,$4E,$47,$20,$41 ; "FIRING A"
$725B  20 53 48 45 4C 4C 20 20  .byte $20,$53,$48,$45,$4C,$4C,$20,$20 ; " SHELL"
$7263  43 4F 53 54 53 20 4F 4E  .byte $43,$4F,$53,$54,$53,$20,$4F,$4E ; "COSTS ON"
$726B  45 20 50 4F 49 4E 54 2E  .byte $45,$20,$50,$4F,$49,$4E,$54,$2E ; "E POINT."
$7273  00 A2 0C A0 11 20 66 71  .byte $00,$A2,$0C,$A0,$11,$20,$66,$71
$727B  54 41 52 47 45 54 20 20  .byte $54,$41,$52,$47,$45,$54,$20,$20 ; "TARGET"
$7283  20 20 50 4F 49 4E 54 53  .byte $20,$20,$50,$4F,$49,$4E,$54,$53 ; "  POINTS"
$728B  00 A2 0C A0 12 20 66 71  .byte $00,$A2,$0C,$A0,$12,$20,$66,$71
$7293  3D 3D 3D 3D 3D 3D 20 20  .byte $3D,$3D,$3D,$3D,$3D,$3D,$20,$20 ; "======"
$729B  20 20 3D 3D 3D 3D 3D 3D  .byte $20,$20,$3D,$3D,$3D,$3D,$3D,$3D ; "  ======"
$72A3  00 A2 0C A0 13 20 66 71  .byte $00,$A2,$0C,$A0,$13,$20,$66,$71
$72AB  42 4F 4D 42 20 20 20 20  .byte $42,$4F,$4D,$42,$20,$20,$20,$20 ; "BOMB"
$72B3  20 20 20 20 20 20 32 35  .byte $20,$20,$20,$20,$20,$20,$32,$35
$72BB  00 A2 0C A0 14 20 66 71  .byte $00,$A2,$0C,$A0,$14,$20,$66,$71
$72C3  48 45 4C 49 43 4F 50 54  .byte $48,$45,$4C,$49,$43,$4F,$50,$54 ; "HELICOPT"
$72CB  45 52 20 20 20 20 20 35  .byte $45,$52,$20,$20,$20,$20,$20,$35 ; "ER     5"
$72D3  00 A2 0C A0 15 20 66 71  .byte $00,$A2,$0C,$A0,$15,$20,$66,$71
$72DB  4A 45 54 20 20 20 20 20  .byte $4A,$45,$54,$20,$20,$20,$20,$20
$72E3  20 20 20 20 20 20 20 35  .byte $20,$20,$20,$20,$20,$20,$20,$35
$72EB  00 A2 0C A0 16 20 66 71  .byte $00,$A2,$0C,$A0,$16,$20,$66,$71
$72F3  50 41 52 41 54 52 4F 4F  .byte $50,$41,$52,$41,$54,$52,$4F,$4F ; "PARATROO"
$72FB  50 45 52 20 20 4A 4A 4A  .byte $50,$45,$52,$20,$20,$4A,$4A,$4A ; "PER  JJJ"

; ── $7303  text_dup  [text] ──
; 未引用的重复文本例程副本（$7131-$71A2 的副本，主程序不调用）。

text_dup:
$7303  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$7306  A5 7D     LDA $7D          ; A ← [$007D]
$7308  29 0F     AND #$0F         ; A ← A & #$0F
$730A  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$730D  A5 7C     LDA $7C          ; A ← [$007C]
$730F  4A        LSR A            ; A ← 逻辑右移一位
$7310  4A        LSR A            ; A ← 逻辑右移一位
$7311  4A        LSR A            ; A ← 逻辑右移一位
$7312  4A        LSR A            ; A ← 逻辑右移一位
$7313  20 55 71  JSR $7155        ; 调用 PrintDec16_PrintMaybe
$7316  A5 7C     LDA $7C          ; A ← [$007C]
$7318  29 0F     AND #$0F         ; A ← A & #$0F
$731A  4C 60 71  JMP $7160        ; 跳转 PrintDec16_PrintChar
$731D  A6 7E     LDX $7E          ; X ← [$007E]
$731F  D0 07     BNE $7328        ; 若 Z=0 则跳转 $7328
$7321  85 7E     STA $7E          ; [$007E] ← A
$7323  C9 00     CMP #$00         ; 比较 A 与 #$00
$7325  D0 01     BNE $7328        ; 若 Z=0 则跳转 $7328
$7327  60        RTS              ; 返回
$7328  18        CLC              ; 清进位 C
$7329  69 30     ADC #$30         ; A ← A + #$30 + C
$732B  4C 9A 71  JMP $719A        ; 跳转 output_char
$732E  20 8A 71  JSR $718A        ; 调用 set_text_ptr
$7331  68        PLA              ; 出栈 → A
$7332  85 7A     STA $7A          ; [$007A] ← A
$7334  68        PLA              ; 出栈 → A
$7335  85 7B     STA $7B          ; [$007B] ← A
$7337  E6 7A     INC $7A          ; [$007A] ← [$007A]+1
$7339  D0 02     BNE $733D        ; 若 Z=0 则跳转 $733D
$733B  E6 7B     INC $7B          ; [$007B] ← [$007B]+1
$733D  A0 00     LDY #$00         ; Y ← #$00
$733F  B1 7A     LDA ($7A),Y      ; A ← [($7A)+Y]
$7341  F0 08     BEQ $734B        ; 若 Z=1 则跳转 $734B
$7343  09 80     ORA #$80         ; A ← A | #$80
$7345  20 9A 71  JSR $719A        ; 调用 output_char
$7348  4C 6F 71  JMP $716F        ; 跳转 PrintDec16_Loop
$734B  A5 7B     LDA $7B          ; A ← [$007B]
$734D  48        PHA              ; 压栈 A
$734E  A5 7A     LDA $7A          ; A ← [$007A]
$7350  48        PHA              ; 压栈 A
$7351  60        RTS              ; 返回
$7352  86 78     STX $78          ; [$0078] ← X
$7354  98        TYA              ; A ← Y
$7355  0A        ASL A            ; A ← 左移一位
$7356  A8        TAY              ; Y ← A
$7357  B9 A3 71  LDA $71A3,Y      ; A ← [text_line_addrs $71A3+Y]
$735A  85 76     STA $76          ; [$0076] ← A
$735C  B9 A4 71  LDA $71A4,Y      ; A ← [$71A4+Y]
$735F  85 77     STA $77          ; [$0077] ← A
$7361  60        RTS              ; 返回
$7362  A4 78     LDY $78          ; Y ← [$0078]
$7364  09 80     ORA #$80         ; A ← A | #$80
$7366  91 76     STA ($76),Y      ; [($76)+Y] ← A
$7368  E6 78     INC $78          ; [$0078] ← [$0078]+1
$736A  60        RTS              ; 返回

text_line_addrs_dup:
$736B  00 04 80 04 00 05 80 05  .byte $00,$04,$80,$04,$00,$05,$80,$05 ; 文本页行地址表副本（未引用）
$7373  00 06 80 06 00 07 80 07  .byte $00,$06,$80,$06,$00,$07,$80,$07
$737B  28 04 A8 04 28 05 A8 05  .byte $28,$04,$A8,$04,$28,$05,$A8,$05
$7383  28 06 A8 06 28 07 A8 07  .byte $28,$06,$A8,$06,$28,$07,$A8,$07
$738B  50 04 D0 04 50 05 D0 05  .byte $50,$04,$D0,$04,$50,$05,$D0,$05
$7393  50 06 D0 06 50 07 D0 07  .byte $50,$06,$D0,$06,$50,$07,$D0,$07

extra_table:
$739B  00 00 00 47 04 44 04 30  .byte $00,$00,$00,$47,$04,$44,$04,$30 ; 未引用数据表（疑似角度/速度表）
$73A3  04 0E 04 EC 03 DA 03 D5  .byte $04,$0E,$04,$EC,$03,$DA,$03,$D5
$73AB  03 BE 03 B9 03 8B 03 5D  .byte $03,$BE,$03,$B9,$03,$8B,$03,$5D
$73B3  03 2F 03 01 03 D3 02 A5  .byte $03,$2F,$03,$01,$03,$D3,$02,$A5
$73BB  02 77 02 49 02 3D 02 38  .byte $02,$77,$02,$49,$02,$3D,$02,$38
$73C3  02 13 02 E5 01 B7 01 89  .byte $02,$13,$02,$E5,$01,$B7,$01,$89
$73CB  01 73 01 5D 01 47 01 31  .byte $01,$73,$01,$5D,$01,$47,$01,$31
$73D3  01 1B 01 05 01 D4 00 CF  .byte $01,$1B,$01,$05,$01,$D4,$00,$CF
$73DB  00 C8 00 C3 00 B4 00 B3  .byte $00,$C8,$00,$C3,$00,$B4,$00,$B3
$73E3  00 9E 00 9D 00 90 00 8D  .byte $00,$9E,$00,$9D,$00,$90,$00,$8D
$73EB  00 27 00 2A 04 27 04 0E  .byte $00,$27,$00,$2A,$04,$27,$04,$0E
$73F3  04 0B 04 04 00 00 00 A6  .byte $04,$0B,$04,$04,$00,$00,$00,$A6
$73FB  04 00 00 02 00           .byte $04,$00,$00,$02,$00

```

## 统计

- 编译指令：**3163** 条（另列出未引用的重复文本例程 **55** 条）
- 代码字节：**6796** 字节
- 数据字节：**7180** 字节（含启动桩与程序尾部字符串/填充）
- 标签：**553** 个

## 重新生成

```bash
cd sabotage_js
SABOTAGE_BIN=/path/to/Sabotage node workshop/tools/compile_sabotage.js
SABOTAGE_BIN=/path/to/Sabotage node workshop/tools/gen_disassembly.js
```
