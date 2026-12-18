//! 【P238a】witnesses for the **callee** half of the same address debt: the two routine entries the
//! fused layer used to call by spelling the operand bytes of `JSR $addr` by hand —
//! `add_shrapnel`(`$510E`) and `increase_score`(`$5BB8`).
//!
//! ★Why this class needed its own ruler at all: the ledger counts a `0x…` literal of **three or
//! more** digits, and a split callee spells its address as `0x0E, 0x51` — two digits each. So all
//! 86 calls of this class were invisible to 【P165a】's gate, and ★naming one moves `bare` by zero.
//! [`crate::hex_ledger_tests`] now carries a second ruler that counts the class; this module answers
//! the question a ruler cannot answer — whether the word it counts is the word the machine prints.
//!
//! Four claims, each held from a different side:
//! 1. the name is the listing's own routine word, seen **three** ways (routine-table range row,
//!    lowercase label above the first instruction, `── $ADDR  name  [group] ──` section header) —
//!    【P232a】's ruler, for an entry that carries no CamelCase symbol of its own;
//! 2. ★the fused layer calls each routine **exactly as often as the ROM does** (7 and 6), read once
//!    from the listing's `JSR` rows and once from the fused layer's own uses;
//! 3. the registry's own doc cites that count and quotes the section header, so the next reader can
//!    check the claim without re-running anything;
//! 4. ★no address the registry already names may come back as its two operand bytes — the exact
//!    shape this class was — checked against every four-digit constant in the registry, which is
//!    what stops 【P238a】's work from quietly un-doing itself a dozen batches from now.
//!
//! Not proven here: that `jsr_abs` has the same bus behaviour as the spelled-out `jsr_push` — that
//! is the equivalence stream (`routine_equiv`, which the wrapper was written to pass, and which
//! stays the only witness for it); nor that a burst or a score change ever happens in a real frame
//! (the page and kill goldens pin those); nor anything about the callees still spelled as
//! bytes (【P241a】 brought that count to **48**), which now sit on the second ruler instead of outside every ruler.

use crate::domain_bomb_dispatch_naming_tests::{
    dead_copy_spans, doc_of, fused_calls, fused_layer, fused_uses, listing_text, registry,
};
use crate::domain_flier_shot_scratch_naming_tests::words;
use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    ADD_BOMB_SHRAPNEL_ENTRY, ADD_SHRAPNEL_ENTRY, BOMB_SHOT_FX_ENTRY, CHECK_BUTTON_ENTRY,
    CHECK_FALL_HIT_ENTRY, CHECK_SABOTAGE_ANIM_WALK_RETURN, CHECK_SABOTAGE_DRAW_WALK_RETURN,
    CHECK_SABOTAGE_ENTRY, DELAY_168_ENTRY, DO_DRAW_SCORE_ENTRY, DO_UPDATES_ENTRY,
    DRAW_BOMB_BOMB_FX_RETURN, DRAW_BOMB_ENTRY, DRAW_GUN_BASE_ENTRY, DRAW_PARA_BODY_ENTRY,
    DRAW_PARA_CHUTE_ENTRY, DRAW_PARA_NO_CHUTE_ENTRY, DRAW_SCORE_TRAMPOLINE, DRAW_SHRAP_FRAG_ENTRY,
    DRAW_WALKING_PARA_ENTRY, DROP_PARA_ENTRY, ERASE_DRAW_FLIER_ENTRY, EXPLODE_GUN_BASE_RETURN,
    EXPLODE_GUN_ENTRY, EXPLODE_GUN_REDRAW_RETURN, EXPLODE_GUN_SHRAPNEL_RETURN, EXPLODE_PARA_ENTRY,
    FIRE_SHELL_ENTRY, FIRE_SHELL_SCORE_RETURN, GET_SHRAPNEL_BITMAP_ENTRY, INCREASE_SCORE_ENTRY,
    MAKE_SOUNDS_ENTRY, OUTPUT_CHAR_ENTRY, PRINT_DEC16_ENTRY, PRINT_STRING_ENTRY, PRINT_TITLE_ENTRY,
    READ_PADDLE_ENTRY, REDRAW_GUN_ENTRY, REDUCE_SCORE_ENTRY, SELF_DESTRUCT_ENTRY,
    SET_TEXT_PTR_ENTRY, SHRAP_FRAG_GATE_ENTRY, TEST_BOMB_SHOT_ENTRY, TEST_FLIER_SHOT_ENTRY,
    TEST_PARA_SHOT_ENTRY, TEST_PARA_SHOT_SCORE_RETURN, TEST_PARA_SHOT_SHRAPNEL_RETURN,
    TEST_SHRP_HIT_FLIER_BITMAP_RETURN, TEST_SHRP_HIT_FLIER_ENTRY, TEST_SHRP_HIT_FLIER_SCORE_RETURN,
    TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN, TEST_SHRP_HIT_PARA_BITMAP_RETURN,
    TEST_SHRP_HIT_PARA_ENTRY, TEST_SHRP_HIT_PARA_SCORE_RETURN, TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN,
    TRY_CREATE_FLIER_ENTRY, TRY_DROP_PARA_ENTRY, UPDATE_FLIERS_ENTRY,
    UPDATE_FLIERS_ERASE_DRAW_RETURN, UPDATE_PARAS_ENTRY, UPDATE_SHELLS_ENTRY,
    UPDATE_SHELLS_TEST_BOMB_RETURN, UPDATE_SHELLS_TEST_FLIER_RETURN,
    UPDATE_SHELLS_TEST_PARA_RETURN, UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN, UPDATE_SHRAPNEL_ENTRY,
    UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN, UPDATE_SHRAPNEL_ERASE_FRAG_RETURN,
    UPDATE_SHRAPNEL_GATE_RETURN, UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN,
    UPDATE_SHRAPNEL_TEST_FLIER_RETURN, UPDATE_SHRAPNEL_TEST_PARA_RETURN,
};

/// A callee the fused layer now calls by name: our constant, the address, the routine word the
/// listing uses, the routine-table row that starts at that address, how many `JSR`s the ROM itself
/// makes into it, and how many calls the fused layer makes with the name.
/// ★The two counts are **measured separately**, not derived from each other: 【P239a】's
/// `do_draw_score` is the case where they differ, because the machine also reaches it through the
/// `DrawScore:` trampoline at `$5BDC`, which this crate inlines. `tail_note` has to explain any
/// difference — an unexplained one is exactly what a silently duplicated call would look like.
struct Callee {
    name: &'static str,
    addr: u16,
    routine: &'static str,
    group: &'static str,
    table_row: &'static str,
    rom_calls: usize,
    fused_calls: usize,
    tail_note: &'static str,
}

const CALLEES: [Callee; 41] = [
    Callee {
        name: "ADD_SHRAPNEL_ENTRY",
        addr: ADD_SHRAPNEL_ENTRY,
        routine: "add_shrapnel",
        group: "shrapnel",
        table_row: "| `$510E` | `$526C` | shrapnel | `add_shrapnel` |",
        rom_calls: 7,
        fused_calls: 7,
        tail_note: "",
    },
    Callee {
        name: "INCREASE_SCORE_ENTRY",
        addr: INCREASE_SCORE_ENTRY,
        routine: "increase_score",
        group: "score",
        table_row: "| `$5BB8` | `$5BE0` | score | `increase_score` |",
        rom_calls: 6,
        fused_calls: 6,
        tail_note: "",
    },
    Callee {
        name: "REDUCE_SCORE_ENTRY",
        addr: REDUCE_SCORE_ENTRY,
        routine: "reduce_score",
        group: "score",
        table_row: "| `$5BE6` | `$5C12` | score | `reduce_score` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "DO_DRAW_SCORE_ENTRY",
        addr: DO_DRAW_SCORE_ENTRY,
        routine: "do_draw_score",
        group: "score",
        table_row: "| `$5C12` | `$5C9D` | score | `do_draw_score` |",
        rom_calls: 4,
        fused_calls: 5,
        tail_note: "one call per `JMP $5BDC`, the `DrawScore` trampoline this crate inlines",
    },
    Callee {
        name: "EXPLODE_GUN_ENTRY",
        addr: EXPLODE_GUN_ENTRY,
        routine: "explode_gun",
        group: "sound",
        table_row: "| `$6C06` | `$6C31` | sound | `explode_gun` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "DRAW_GUN_BASE_ENTRY",
        addr: DRAW_GUN_BASE_ENTRY,
        routine: "draw_gun_base",
        group: "sound",
        table_row: "| `$6C31` | `$6C5B` | sound | `draw_gun_base` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "MAKE_SOUNDS_ENTRY",
        addr: MAKE_SOUNDS_ENTRY,
        routine: "make_sounds",
        group: "sound",
        table_row: "| `$6C5C` | `$6CD5` | sound | `make_sounds` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    // 【P241a】the `para` group: the busy-wait, the body entry of the sprite routine, and its death.
    Callee {
        name: "DELAY_168_ENTRY",
        addr: DELAY_168_ENTRY,
        routine: "delay_168",
        group: "para",
        table_row: "| `$4BC3` | `$4BCB` | para | `delay_168` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "DRAW_PARA_NO_CHUTE_ENTRY",
        addr: DRAW_PARA_NO_CHUTE_ENTRY,
        routine: "draw_para_no_chute",
        group: "para",
        table_row: "| `$4BCB` | `$4C32` | para | `draw_para_no_chute` |",
        rom_calls: 3,
        fused_calls: 3,
        tail_note: "",
    },
    Callee {
        name: "EXPLODE_PARA_ENTRY",
        addr: EXPLODE_PARA_ENTRY,
        routine: "explode_para",
        group: "para",
        table_row: "| `$4D36` | `$4D4A` | para | `explode_para` |",
        rom_calls: 3,
        fused_calls: 3,
        tail_note: "",
    },
    // 【P242a】the gun's own redraw, reached from `late_entry` and from inside `explode_gun`.
    Callee {
        name: "REDRAW_GUN_ENTRY",
        addr: REDRAW_GUN_ENTRY,
        routine: "redraw_gun",
        group: "gun",
        table_row: "| `$4624` | `$469D` | gun | `redraw_gun` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    }, // 【P244a】the three shot tests one shell runs through. ★Each is called from exactly one
    // place — `update_shells`'s loop — so this row is the whole of the routine's incoming traffic.
    Callee {
        name: "TEST_PARA_SHOT_ENTRY",
        addr: TEST_PARA_SHOT_ENTRY,
        routine: "test_para_shot",
        group: "shells",
        table_row: "| `$6018` | `$60AD` | shells | `test_para_shot` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "TEST_BOMB_SHOT_ENTRY",
        addr: TEST_BOMB_SHOT_ENTRY,
        routine: "test_bomb_shot",
        group: "shells",
        table_row: "| `$5FCF` | `$6018` | shells | `test_bomb_shot` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "TEST_FLIER_SHOT_ENTRY",
        addr: TEST_FLIER_SHOT_ENTRY,
        routine: "test_flier_shot",
        group: "flier",
        table_row: "| `$688A` | `$6923` | flier | `test_flier_shot` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    // ── 【P246a】 three more routine entries, taken from the lines that were **bare on both
    // rulers**: `jsr_to(c, bus, 0x20, 0x54, 0x5313)` owed this file a callee word and the four-digit
    // ledger a landing byte. ★All three carry label + routine-table row + section header, so the
    // three-way ruler runs unchanged, and ★the ROM call counts below are the whole reason those
    // landing bytes exist — each `JSR` row here is some return point's call site.
    Callee {
        name: "DRAW_SHRAP_FRAG_ENTRY",
        addr: DRAW_SHRAP_FRAG_ENTRY,
        routine: "draw_shrap_frag",
        group: "shrapnel",
        table_row: "| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "TEST_SHRP_HIT_PARA_ENTRY",
        addr: TEST_SHRP_HIT_PARA_ENTRY,
        routine: "test_shrp_hit_para",
        group: "shrapnel",
        table_row: "| `$5491` | `$5552` | shrapnel | `test_shrp_hit_para` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "TEST_SHRP_HIT_FLIER_ENTRY",
        addr: TEST_SHRP_HIT_FLIER_ENTRY,
        routine: "test_shrp_hit_flier",
        group: "shrapnel",
        table_row: "| `$5552` | `$5646` | shrapnel | `test_shrp_hit_flier` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    }, // 【P247a】the two entries whose bare copies also sat on a dispatch arm. ★Each was spelled
    // twice in production (operand bytes **and** a `match c.pc` arm), so naming one moves `bare`
    // twice — and `erase_draw_flier`'s own tail `JMP $636A` re-enters its draw loop, which is a
    // back edge inside the routine, not a second caller.
    Callee {
        name: "ERASE_DRAW_FLIER_ENTRY",
        addr: ERASE_DRAW_FLIER_ENTRY,
        routine: "erase_draw_flier",
        group: "flier",
        table_row: "| `$6368` | `$6418` | flier | `erase_draw_flier` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "BOMB_SHOT_FX_ENTRY",
        addr: BOMB_SHOT_FX_ENTRY,
        routine: "bomb_shot_fx",
        group: "bomb",
        table_row: "| `$6B1D` | `$6B2F` | bomb | `bomb_shot_fx` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    }, // 【P249a】the four entries that were bare in **two** productions each — the operand bytes
    // of a hand-spelled call **and** a `match c.pc` arm. ★For the first time in this ledger every
    // address in a batch is also a dispatch key, which is why one name takes two sites off the
    // four-digit ruler here. `add_bomb_shrapnel` closes the bomb-death family: it is the callee of
    // 【P247a】's `bomb_shot_fx`, so shot-down and ground-hit now spawn debris through named bytes.
    Callee {
        name: "CHECK_BUTTON_ENTRY",
        addr: CHECK_BUTTON_ENTRY,
        routine: "check_button",
        group: "input",
        table_row: "| `$423F` | `$4261` | input | `check_button` |",
        rom_calls: 3,
        fused_calls: 3,
        tail_note: "",
    },
    Callee {
        name: "DRAW_WALKING_PARA_ENTRY",
        addr: DRAW_WALKING_PARA_ENTRY,
        routine: "draw_walking_para",
        group: "sabotage",
        table_row: "| `$5A6B` | `$5B26` | sabotage | `draw_walking_para` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "DRAW_BOMB_ENTRY",
        addr: DRAW_BOMB_ENTRY,
        routine: "draw_bomb",
        group: "bomb",
        table_row: "| `$6A87` | `$6B1D` | bomb | `draw_bomb` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "ADD_BOMB_SHRAPNEL_ENTRY",
        addr: ADD_BOMB_SHRAPNEL_ENTRY,
        routine: "add_bomb_shrapnel",
        group: "bomb",
        table_row: "| `$6B2F` | `$6B49` | bomb | `add_bomb_shrapnel` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    // ★【P273a】the text-printing family: five routine starts, one batch, because they are one
    // family in the listing (group `text`) and one family in the machine — `print_title` is the only
    // thing in the ROM that prints anything, and the other four are the machinery it prints through.
    Callee {
        name: "PRINT_TITLE_ENTRY",
        addr: PRINT_TITLE_ENTRY,
        routine: "print_title",
        group: "text",
        table_row: "| `$6D8C` | `$7131` | text | `print_title` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "PRINT_DEC16_ENTRY",
        addr: PRINT_DEC16_ENTRY,
        routine: "print_dec16",
        group: "text",
        table_row: "| `$7131` | `$7166` | text | `print_dec16` |",
        rom_calls: 2,
        fused_calls: 1,
        tail_note: "both of the machine's two digit-printing `JSR`s (`$6E05`, `$6E25`) funnel \
            through our one `call_print_dec16` helper, which `print_title` reaches twice — ★the call \
            **count** on this name is ours, the two **call sites** are the machine's; 【P273a】 records \
            the helper rather than duplicating the push to make the two numbers wear the same shape",
    },
    Callee {
        name: "PRINT_STRING_ENTRY",
        addr: PRINT_STRING_ENTRY,
        routine: "print_string",
        group: "text",
        table_row: "| `$7166` | `$718A` | text | `print_string` |",
        rom_calls: 24,
        fused_calls: 1,
        tail_note:
            "★the machine's 24 rows all sit inside `print_title` (`$6DA9`…$7108) and our `print_title` \
            already reaches `call_print_string` **24** times — but this name counts **1**, because the \
            helper holds the single `jsr_abs` that pushes `JSR $7166`. ★The 24-for-24 match is a claim \
            of its own, so 【P273a】 pins it separately in \
            [`the_print_helpers_are_reached_exactly_as_often_as_the_rom_calls`] rather than hiding it \
            inside a name count",
    },
    Callee {
        name: "SET_TEXT_PTR_ENTRY",
        addr: SET_TEXT_PTR_ENTRY,
        routine: "set_text_ptr",
        group: "text",
        table_row: "| `$718A` | `$719A` | text | `set_text_ptr` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "OUTPUT_CHAR_ENTRY",
        addr: OUTPUT_CHAR_ENTRY,
        routine: "output_char",
        group: "text",
        table_row: "| `$719A` | `$71A3` | text | `output_char` |",
        rom_calls: 2,
        fused_calls: 3,
        tail_note: "one more reach per `JMP $719A` (the `PrintDec16` tail at `$7163`, which \
                    `print_dec16_char` compiles to `c.pc = OUTPUT_CHAR_ENTRY`)",
    },
    // ── 【P279a】 the naming-debt close 【P273a】's queue ① booked: the last **thirteen** split-byte
    // callees, every one of them a routine the listing labels and books. ★Eleven of the thirteen are
    // called exactly as often as the ROM `JSR`s them (one row, one fused call); the two that are not
    // carry their arithmetic in `tail_note` — `check_fall_hit` folds the ROM's four unrolled quadrant
    // rows into one loop call, and `read_paddle` keeps its two `warm_init_key_loop` rows on the
    // dispatch-key side of the ledger. ★`fire_shell` is the one callee whose second fused call 【P279a】
    // had to lift first: `check_button`'s copy was a hand-inlined bus sequence the split ruler could
    // not see, and it became the named call the machine's own `$4258 JSR` row asks for.
    Callee {
        name: "DROP_PARA_ENTRY",
        addr: DROP_PARA_ENTRY,
        routine: "drop_para",
        group: "para",
        table_row: "| `$454D` | `$4571` | para | `drop_para` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "CHECK_FALL_HIT_ENTRY",
        addr: CHECK_FALL_HIT_ENTRY,
        routine: "check_fall_hit",
        group: "para",
        table_row: "| `$4CE6` | `$4D36` | para | `check_fall_hit` |",
        rom_calls: 4,
        fused_calls: 1,
        tail_note: "the fused layer folds the four unrolled rows into one call inside the four-iteration loop of `draw_para_body_check`",
    },
    Callee {
        name: "UPDATE_FLIERS_ENTRY",
        addr: UPDATE_FLIERS_ENTRY,
        routine: "update_fliers",
        group: "flier",
        table_row: "| `$628A` | `$6368` | flier | `update_fliers` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "UPDATE_SHRAPNEL_ENTRY",
        addr: UPDATE_SHRAPNEL_ENTRY,
        routine: "update_shrapnel",
        group: "shrapnel",
        table_row: "| `$52EE` | `$5420` | shrapnel | `update_shrapnel` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "SELF_DESTRUCT_ENTRY",
        addr: SELF_DESTRUCT_ENTRY,
        routine: "self_destruct",
        group: "protection",
        table_row: "| `$4266` | `$427A` | protection | `self_destruct` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "CHECK_SABOTAGE_ENTRY",
        addr: CHECK_SABOTAGE_ENTRY,
        routine: "check_sabotage",
        group: "sabotage",
        table_row: "| `$58F8` | `$5A6B` | sabotage | `check_sabotage` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "UPDATE_PARAS_ENTRY",
        addr: UPDATE_PARAS_ENTRY,
        routine: "update_paras",
        group: "para",
        table_row: "| `$4ABE` | `$4BC3` | para | `update_paras` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "UPDATE_SHELLS_ENTRY",
        addr: UPDATE_SHELLS_ENTRY,
        routine: "update_shells",
        group: "shells",
        table_row: "| `$5EAC` | `$5FCF` | shells | `update_shells` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "TRY_DROP_PARA_ENTRY",
        addr: TRY_DROP_PARA_ENTRY,
        routine: "try_drop_para",
        group: "para",
        table_row: "| `$441C` | `$454D` | para | `try_drop_para` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "DO_UPDATES_ENTRY",
        addr: DO_UPDATES_ENTRY,
        routine: "do_updates",
        group: "input",
        table_row: "| `$427A` | `$42BB` | input | `do_updates` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "TRY_CREATE_FLIER_ENTRY",
        addr: TRY_CREATE_FLIER_ENTRY,
        routine: "try_create_flier",
        group: "flier",
        table_row: "| `$619A` | `$6277` | flier | `try_create_flier` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "FIRE_SHELL_ENTRY",
        addr: FIRE_SHELL_ENTRY,
        routine: "fire_shell",
        group: "shells",
        table_row: "| `$5DEA` | `$5E83` | shells | `fire_shell` |",
        rom_calls: 2,
        fused_calls: 2,
        tail_note: "",
    },
    Callee {
        name: "READ_PADDLE_ENTRY",
        addr: READ_PADDLE_ENTRY,
        routine: "read_paddle",
        group: "input",
        table_row: "| `$4212` | `$423F` | input | `read_paddle` |",
        rom_calls: 3,
        fused_calls: 1,
        tail_note: "the other two rows sit in `warm_init_key_loop`, which this crate does not re-implement; those two `JSR`s land pc on the dispatch key instead",
    },
];

/// A label-less **return point** inside `explode_gun` (【P240a】): the byte the machine lands on
/// after one of that routine's own three `JSR`s. ★None of the three carries a listing label, so the
/// name is ours and claims only which call returns here — which is why the ruler asks the ROM four
/// things (three-byte `JSR`, opcode `$20`, operand = the callee, `addr == call_site + 3`) and the
/// landing byte one thing of its own, and then asks the listing for the **absence** of a label.
struct ReturnPoint {
    name: &'static str,
    addr: u16,
    call_site: u16,
    callee: &'static str,
    callee_addr: u16,
    landing: (&'static str, &'static str),
    needle: &'static str,
}

const RETURNS: [ReturnPoint; 21] = [
    ReturnPoint {
        name: "EXPLODE_GUN_REDRAW_RETURN",
        addr: EXPLODE_GUN_REDRAW_RETURN,
        call_site: 0x6C0B,
        callee: "redraw_gun",
        callee_addr: 0x4624,
        landing: ("LDA", "$6C5B"),
        // 【P242a】the callee of this call is named now, so the needle moved with it.
        needle: "jsr_to_abs(c, bus, REDRAW_GUN_ENTRY, EXPLODE_GUN_REDRAW_RETURN)",
    },
    ReturnPoint {
        name: "EXPLODE_GUN_BASE_RETURN",
        addr: EXPLODE_GUN_BASE_RETURN,
        call_site: 0x6C13,
        callee: "draw_gun_base",
        callee_addr: 0x6C31,
        landing: ("LDA", "#$01"),
        needle: "jsr_to_abs(c, bus, DRAW_GUN_BASE_ENTRY, EXPLODE_GUN_BASE_RETURN)",
    },
    ReturnPoint {
        name: "EXPLODE_GUN_SHRAPNEL_RETURN",
        addr: EXPLODE_GUN_SHRAPNEL_RETURN,
        call_site: 0x6C2D,
        callee: "add_shrapnel",
        callee_addr: 0x510E,
        landing: ("RTS", ""),
        needle: "jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, EXPLODE_GUN_SHRAPNEL_RETURN)",
    }, // 【P244a】the three bail-outs of `update_shells`. ★All three land on the same instruction
    // (`BCC $5FBB`, the shared disable) and differ only in the displacement and in which `JSR`
    // reached them — which is why the ruler asks for the call site, not for a unique landing.
    ReturnPoint {
        name: "UPDATE_SHELLS_TEST_PARA_RETURN",
        addr: UPDATE_SHELLS_TEST_PARA_RETURN,
        call_site: 0x5F7A,
        callee: "test_para_shot",
        callee_addr: 0x6018,
        landing: ("BCC", "$5FBB"),
        needle: "jsr_to_abs(c, bus, TEST_PARA_SHOT_ENTRY, UPDATE_SHELLS_TEST_PARA_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHELLS_TEST_BOMB_RETURN",
        addr: UPDATE_SHELLS_TEST_BOMB_RETURN,
        call_site: 0x5F7F,
        callee: "test_bomb_shot",
        callee_addr: 0x5FCF,
        landing: ("BCC", "$5FBB"),
        needle: "jsr_to_abs(c, bus, TEST_BOMB_SHOT_ENTRY, UPDATE_SHELLS_TEST_BOMB_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHELLS_TEST_FLIER_RETURN",
        addr: UPDATE_SHELLS_TEST_FLIER_RETURN,
        call_site: 0x5F8E,
        callee: "test_flier_shot",
        callee_addr: 0x688A,
        landing: ("BCC", "$5FBB"),
        needle: "jsr_to_abs(c, bus, TEST_FLIER_SHOT_ENTRY, UPDATE_SHELLS_TEST_FLIER_RETURN)",
    },
    // ── 【P245a】 the cheaper shape 【P244a】 left behind: in these seven the **callee already has
    // a name**, only the landing byte was still spelled `0x…`. ★Five routines, seven return bytes,
    // none of the seven carries a listing label, so each name claims only which call returns here.
    // Two pairs share a landing byte (`$553E` and `$5632` are both `LDX $85`; `$5525`/`$562B` are
    // the `LDA #imm` that opens a pay block) — ★which is why the ruler asks the call site and never
    // what the byte is worth. `$5E82` is the odd one: it lands on the caller's own last `RTS`.
    ReturnPoint {
        name: "TEST_SHRP_HIT_PARA_SCORE_RETURN",
        addr: TEST_SHRP_HIT_PARA_SCORE_RETURN,
        call_site: 0x5522,
        callee: "increase_score",
        callee_addr: 0x5BB8,
        landing: ("LDA", "#$00"),
        needle: "jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_SHRP_HIT_PARA_SCORE_RETURN)",
    },
    ReturnPoint {
        name: "TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN",
        addr: TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN,
        call_site: 0x553B,
        callee: "add_shrapnel",
        callee_addr: 0x510E,
        landing: ("LDX", "$85"),
        needle: "jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN)",
    },
    ReturnPoint {
        name: "TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN",
        addr: TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN,
        call_site: 0x5628,
        callee: "add_shrapnel",
        callee_addr: 0x510E,
        landing: ("LDA", "#$05"),
        needle: "jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN)",
    },
    ReturnPoint {
        name: "TEST_SHRP_HIT_FLIER_SCORE_RETURN",
        addr: TEST_SHRP_HIT_FLIER_SCORE_RETURN,
        call_site: 0x562F,
        callee: "increase_score",
        callee_addr: 0x5BB8,
        landing: ("LDX", "$85"),
        needle: "jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_SHRP_HIT_FLIER_SCORE_RETURN)",
    },
    ReturnPoint {
        name: "FIRE_SHELL_SCORE_RETURN",
        addr: FIRE_SHELL_SCORE_RETURN,
        call_site: 0x5E7F,
        callee: "reduce_score",
        callee_addr: 0x5BE6,
        landing: ("RTS", ""),
        needle: "jsr_to_abs(c, bus, REDUCE_SCORE_ENTRY, FIRE_SHELL_SCORE_RETURN)",
    },
    ReturnPoint {
        name: "TEST_PARA_SHOT_SHRAPNEL_RETURN",
        addr: TEST_PARA_SHOT_SHRAPNEL_RETURN,
        call_site: 0x6089,
        callee: "add_shrapnel",
        callee_addr: 0x510E,
        landing: ("LDX", "$82"),
        needle: "jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_PARA_SHOT_SHRAPNEL_RETURN)",
    },
    ReturnPoint {
        name: "TEST_PARA_SHOT_SCORE_RETURN",
        addr: TEST_PARA_SHOT_SCORE_RETURN,
        call_site: 0x60A6,
        callee: "increase_score",
        callee_addr: 0x5BB8,
        landing: ("LDX", "$83"),
        needle: "jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_PARA_SHOT_SCORE_RETURN)",
    },
    // ── 【P246a】 four more label-less landings, all inside `update_shrapnel`. ★These are the
    // return halves of the double-bare lines, so the same `JSR` also appears in [`CALLEES`] above —
    // one call, two names, two rulers. ★Two of the four land on an `LDX`/`INC` that walks the
    // fragment index (`$5313`, `$5373`), two on a branch that skips the rest of the probe
    // (`$535B`, `$5360`); ★`$5360`'s branch is `90 00`, a displacement of zero.
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_ERASE_FRAG_RETURN",
        addr: UPDATE_SHRAPNEL_ERASE_FRAG_RETURN,
        call_site: 0x5310,
        callee: "draw_shrap_frag",
        callee_addr: 0x5420,
        landing: ("INC", "$85"),
        needle: "jsr_to_abs(c, bus, DRAW_SHRAP_FRAG_ENTRY, UPDATE_SHRAPNEL_ERASE_FRAG_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN",
        addr: UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN,
        call_site: 0x5370,
        callee: "draw_shrap_frag",
        callee_addr: 0x5420,
        landing: ("LDX", "$85"),
        needle: "jsr_to_abs(c, bus, DRAW_SHRAP_FRAG_ENTRY, UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_TEST_PARA_RETURN",
        addr: UPDATE_SHRAPNEL_TEST_PARA_RETURN,
        call_site: 0x5358,
        callee: "test_shrp_hit_para",
        callee_addr: 0x5491,
        landing: ("BCC", "$5362"),
        needle: "jsr_to_abs(c, bus, TEST_SHRP_HIT_PARA_ENTRY, UPDATE_SHRAPNEL_TEST_PARA_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_TEST_FLIER_RETURN",
        addr: UPDATE_SHRAPNEL_TEST_FLIER_RETURN,
        call_site: 0x535D,
        callee: "test_shrp_hit_flier",
        callee_addr: 0x5552,
        landing: ("BCC", "$5362"),
        needle: "jsr_to_abs(c, bus, TEST_SHRP_HIT_FLIER_ENTRY, UPDATE_SHRAPNEL_TEST_FLIER_RETURN)",
    }, // 【P247a】the two landings left by the flier's erase-and-draw call and the bomb's own death.
    // ★`$6304` reloads the slot index (`A6 7D LDX $7D`) at the very byte the call returns to;
    // `$6B0C` leaves the four-line shell scan through `JMP $6B18` (the bail), not through the
    // next-shell edge at `$6B0F` — the two landings are as different as the two calls were.
    ReturnPoint {
        name: "UPDATE_FLIERS_ERASE_DRAW_RETURN",
        addr: UPDATE_FLIERS_ERASE_DRAW_RETURN,
        call_site: 0x6301,
        callee: "erase_draw_flier",
        callee_addr: 0x6368,
        landing: ("LDX", "$7D"),
        needle: "jsr_to_abs(c, bus, ERASE_DRAW_FLIER_ENTRY, UPDATE_FLIERS_ERASE_DRAW_RETURN)",
    },
    ReturnPoint {
        name: "DRAW_BOMB_BOMB_FX_RETURN",
        addr: DRAW_BOMB_BOMB_FX_RETURN,
        call_site: 0x6B09,
        callee: "bomb_shot_fx",
        callee_addr: 0x6B1D,
        landing: ("JMP", "$6B18"),
        needle: "jsr_to_abs(c, bus, BOMB_SHOT_FX_ENTRY, DRAW_BOMB_BOMB_FX_RETURN)",
    }, // 【P249a】the two landings of `draw_walking_para`, both left inside `check_sabotage`.
    // ★`$5A6A` is that routine's own closing `RTS`: the last byte of `check_sabotage` calls the
    // **next** routine in the table, and the machine returns from the callee straight into the
    // caller's caller. The disassembler prints `CheckSabotage_DoDraw` above the `JSR`, not above
    // this byte, which is the sharpest case yet for the call-site keying 【P245a】 introduced.
    ReturnPoint {
        name: "CHECK_SABOTAGE_ANIM_WALK_RETURN",
        addr: CHECK_SABOTAGE_ANIM_WALK_RETURN,
        call_site: 0x59F9,
        callee: "draw_walking_para",
        callee_addr: 0x5A6B,
        landing: ("LDY", "$5B26"),
        needle: "jsr_to_abs(c, bus, DRAW_WALKING_PARA_ENTRY, CHECK_SABOTAGE_ANIM_WALK_RETURN)",
    },
    ReturnPoint {
        name: "CHECK_SABOTAGE_DRAW_WALK_RETURN",
        addr: CHECK_SABOTAGE_DRAW_WALK_RETURN,
        call_site: 0x5A67,
        callee: "draw_walking_para",
        callee_addr: 0x5A6B,
        landing: ("RTS", ""),
        needle: "jsr_to_abs(c, bus, DRAW_WALKING_PARA_ENTRY, CHECK_SABOTAGE_DRAW_WALK_RETURN)",
    },
];

/// ★**Five return points whose callee carries no section header** (【P248a】). 【P240a】's ruler asks
/// the listing for `── $ADDR  callee  [group] ──` at the callee, because that header is what makes a
/// return point's word lookup-able. `$5402` and `$5460` have neither a header nor a routine-table
/// row: they sit **inside** `update_shrapnel`'s and `draw_shrap_frag`'s booked ranges carrying only
/// the synthetic `L_5402:`/`L_5460:`, exactly like 【P241a】's `DRAW_PARA_CHUTE_ENTRY` (which is why
/// it, too, is absent from `CALLEES`). So the shared ruler above cannot speak about them at all —
/// and instead of weakening it for everyone, these five keep the same struct and the same machine
/// questions (three-byte `JSR`, opcode `$20`, operand equal to the entry, `addr == call_site + 3`,
/// the landing byte verbatim, ★no label here), run by [`the_header_less_return_points_still_get_a_full_ruler`],
/// and they join the provenance ruler below through this array.
const HELPER_RETURNS: [ReturnPoint; 5] = [
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN",
        addr: UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN,
        call_site: 0x52FF,
        callee: "GetShrapnelBitmap",
        callee_addr: 0x5402,
        landing: ("LDX", "$85"),
        needle:
            "jsr_to_abs(c, bus, GET_SHRAPNEL_BITMAP_ENTRY, UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN",
        addr: UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN,
        call_site: 0x533E,
        callee: "GetShrapnelBitmap",
        callee_addr: 0x5402,
        landing: ("LDX", "$85"),
        needle: "jsr_to_abs(c, bus, GET_SHRAPNEL_BITMAP_ENTRY, UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN)",
    },
    ReturnPoint {
        name: "UPDATE_SHRAPNEL_GATE_RETURN",
        addr: UPDATE_SHRAPNEL_GATE_RETURN,
        call_site: 0x534A,
        callee: "draw_shrap_frag",
        callee_addr: 0x5460,
        // ★the only landing in this registry whose value **is** the answer the callee left: the
        // gate replies in the carry, and this byte reads it.
        landing: ("BCS", "$5362"),
        needle: "jsr_to_abs(c, bus, SHRAP_FRAG_GATE_ENTRY, UPDATE_SHRAPNEL_GATE_RETURN)",
    },
    ReturnPoint {
        name: "TEST_SHRP_HIT_PARA_BITMAP_RETURN",
        addr: TEST_SHRP_HIT_PARA_BITMAP_RETURN,
        call_site: 0x554D,
        callee: "GetShrapnelBitmap",
        callee_addr: 0x5402,
        landing: ("CLC", ""),
        needle: "jsr_to_abs(c, bus, GET_SHRAPNEL_BITMAP_ENTRY, TEST_SHRP_HIT_PARA_BITMAP_RETURN)",
    },
    ReturnPoint {
        name: "TEST_SHRP_HIT_FLIER_BITMAP_RETURN",
        addr: TEST_SHRP_HIT_FLIER_BITMAP_RETURN,
        call_site: 0x5641,
        callee: "GetShrapnelBitmap",
        callee_addr: 0x5402,
        landing: ("CLC", ""),
        needle: "jsr_to_abs(c, bus, GET_SHRAPNEL_BITMAP_ENTRY, TEST_SHRP_HIT_FLIER_BITMAP_RETURN)",
    },
];

/// The address a routine-table range row **starts** with. ★Read out of the row, never handed to
/// it: a doc line can quote any row it likes, and only the row's own first cell says where the
/// table believes the routine begins.
fn row_start(row: &str) -> u16 {
    let cell = row
        .split('|')
        .nth(1)
        .unwrap_or_else(|| panic!("not a table row: {row}"))
        .trim()
        .trim_matches('`');
    let digits = cell
        .strip_prefix('$')
        .unwrap_or_else(|| panic!("the first cell of {row} does not start with $"));
    u16::from_str_radix(digits, 16).unwrap_or_else(|_| panic!("not a hex address in {row}"))
}

/// A function's body, taken from its signature to the first column-zero close brace. ★Enough for
/// a file whose helpers are written one per line, which is the shape 【P238a】's wrappers are.
fn body_of(text: &str, signature: &str) -> String {
    let at = text
        .find(signature)
        .unwrap_or_else(|| panic!("the fused layer has no {signature}"));
    let rest = &text[at..];
    let end = rest
        .find("\n}")
        .unwrap_or_else(|| panic!("{signature} never closes"));
    rest[..end + 2].to_string()
}

/// ★【P279a】Count the occurrences of `name` that stand **alone**: a hit counts only when neither
/// neighbouring byte is one a longer registry name is built from (`[A-Z0-9_]`). ★Why the count
/// witness cannot read with plain `str::matches`: that is a substring scan, and 【P279a】 added the
/// first pair of registry names where one is the tail of the other — `DROP_PARA_ENTRY` sits inside
/// `TRY_DROP_PARA_ENTRY` — so the scan charged the short name with the long name's call site as
/// well. Hits are found left to right and never overlap, the contract `str::matches` has; only the
/// border rule is new.
fn standalone_matches(text: &str, name: &str) -> usize {
    let bytes = text.as_bytes();
    let built_from = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_';
    let mut hits = 0usize;
    let mut from = 0usize;
    while let Some(at) = text[from..].find(name) {
        let start = from + at;
        let end = start + name.len();
        let before_clear = start == 0 || !built_from(bytes[start - 1]);
        let after_clear = end == bytes.len() || !built_from(bytes[end]);
        if before_clear && after_clear {
            hits += 1;
        }
        from = end;
    }
    hits
}

/// ★**The name is the listing's word, seen three ways** — plus the word ruler, weakened in exactly
/// one documented way: these entries carry no CamelCase symbol, so the only word the constant may
/// add to the listing's own is the role word `ENTRY`. A constant renamed to something else keeps
/// every behaviour test green while severing the name from the machine, which is what this catches.
#[test]
fn the_two_callees_are_the_routine_starts_the_listing_prints_three_ways() {
    let l = listing();
    let text = listing_text();
    for callee in CALLEES {
        assert_eq!(
            row_start(callee.table_row),
            callee.addr,
            "{} claims ${:04X}, but that table row starts somewhere else: {}",
            callee.name,
            callee.addr,
            callee.table_row
        );
        assert!(
            text.contains(callee.table_row),
            "{}: the routine table no longer prints that range row, so the claim that ${:04X} \
             starts `{}` is no longer in the listing: {}",
            callee.name,
            callee.addr,
            callee.routine,
            callee.table_row
        );
        assert!(
            text.contains(&format!(
                "── ${:04X}  {}  [{}] ──",
                callee.addr, callee.routine, callee.group
            )),
            "{}: expected the section header `── ${:04X}  {}  [{}] ──` above the routine this \
             entry names",
            callee.name,
            callee.addr,
            callee.routine,
            callee.group
        );
        let labels = l.labels.get(&callee.addr).unwrap_or_else(|| {
            panic!(
                "{}: the listing should label ${:04X} with the routine name `{}`, the way it \
                 labels every entry this crate names",
                callee.name, callee.addr, callee.routine
            )
        });
        assert!(
            labels.iter().any(|seen| seen == callee.routine),
            "{}: the listing labels ${:04X} {labels:?}, not `{}`",
            callee.name,
            callee.addr,
            callee.routine
        );
        assert!(
            callee.routine.bytes().all(|b| !b.is_ascii_uppercase()),
            "{}: `{}` should be the listing's lowercase routine name; an uppercase means this \
             entry now carries one of the disassembler's own symbols and the block doc above the \
             constant needs re-reading",
            callee.name,
            callee.routine
        );

        let mut ours = words(callee.name);
        let mut theirs = words(callee.routine);
        ours.sort_unstable();
        ours.dedup();
        theirs.sort_unstable();
        theirs.dedup();
        let missing: Vec<&str> = theirs
            .iter()
            .filter(|word| !ours.contains(word))
            .map(String::as_str)
            .collect();
        assert!(
            missing.is_empty(),
            "{} lost a word the listing's routine name `{}` carries: {missing:?}",
            callee.name,
            callee.routine
        );
        let extra: Vec<&str> = ours
            .iter()
            .filter(|word| !theirs.contains(word))
            .map(String::as_str)
            .collect();
        assert_eq!(
            extra,
            ["entry"],
            "{} may add the role word `entry` and nothing else to the listing's own words \
             ({:?} over {:?})",
            callee.name,
            ours,
            theirs
        );
    }
}

/// ★【P273a】the claim the name count **cannot** carry: our text-printing routines reach two
/// helpers (`call_print_string`/`call_print_dec16`) instead of pushing the `JSR` at each of the
/// machine's own call sites, so the callee's name count reads 1 while the machine's `JSR` rows read
/// 24 and 2. ★That gap must not become an unmeasured gap: the arithmetic that used to live in
/// `fused_calls` moves here, where the number being counted is the number that actually has to
/// match — how many times our `print_title` asks the helper to do it.
///
/// ★Both counts are read from the same text the ledger reads, and the definition line is excluded by
/// its `fn ` prefix rather than by a hand-written offset: a helper whose body reached itself, or whose
/// reach count drifted from the ROM's rows, fails here and not in a comment.
#[test]
fn the_print_helpers_are_reached_exactly_as_often_as_the_rom_calls() {
    let fused = fused_uses();
    for (helper, rom_calls) in [("call_print_string", 24usize), ("call_print_dec16", 2)] {
        let needle = format!("{helper}(c, bus);");
        let reaches = fused.matches(&needle).count();
        assert_eq!(
            reaches,
            rom_calls,
            "`{helper}` should be reached {rom_calls} times — the ROM prints {rom_calls} `JSR` rows \
             into the routine behind it; ours reaches it {reaches} times",
        );
        // ★The definition line reads `fn call_print_string<B: Bus>(c: &mut Cpu, bus: &mut B) {`, which
        // the needle above cannot match — the count is reaches, never the definition.
        assert!(
            fused.contains(&format!("fn {helper}<B: Bus>")),
            "`{helper}` should exist exactly once as a helper; if it is gone the count above is \
             measuring nothing"
        );
    }
}

/// ★**Our layer calls each routine exactly as often as the machine does.** The ROM side is read
/// from the listing's own `JSR` rows (each of which must still be annotated with the routine
/// word); the fused side is counted as uses of the constant. ★Both numbers were measured before
/// this batch was written — 7 and 6 — and they are what makes the second ruler's budget more than
/// a number chosen to match whatever the source happens to say. ★【P243a】 added the third reading
/// step: the count runs over `fused_calls()`, which drops the dispatch arms, because a key naming
/// the same entry is not a call the machine made.
///
/// ★【P273a】 added the fourth step for the text family: a `JSR` row printed inside a routine the
/// routine table itself marks **unreferenced** does not count as a call the machine made. The
/// dead copy `text_dup` (`$7303`-`$736B`) duplicates `$7131`-`$71A2`, so it reprints `JSR $7155`/
/// `$718A`/`$719A` rows; the semantic machine's own instruction set (`workshop/gen/
/// sabotage.listing.json`, 3,163 rows, max `$71A2`) never reaches those bytes, and a witness
/// about how often the ROM calls something must not count rows the ROM never runs. The filter
/// proves itself: the batch asserts that at least one row really is excluded, so it cannot rot
/// into a no-op if someone later trims the dead-copy column out of the table.
///
/// ★【P279a】 added the fifth step for the registry's own growth: the fused side now counts with
/// [`standalone_matches`], not `str::matches`. This batch added the first pair of names where one
/// is the tail of the other — `DROP_PARA_ENTRY` sits inside `TRY_DROP_PARA_ENTRY` — and a
/// substring scan charged the short name with the long name's call site as well, reading 2 for a
/// routine the fused layer calls once. The self-witness below pins the rule both ways.
#[test]
fn the_fused_layer_calls_each_callee_exactly_as_often_as_the_rom_does() {
    let l = listing();
    let fused = fused_calls();
    let dead = dead_copy_spans();
    assert!(
        !dead.is_empty(),
        "the dead-copy filter below needs the routine table to still mark its unreferenced copies \
         (【P273a】 reads them from the `span` rows of `DISASSEMBLY.md`)"
    );
    let in_dead_copy = |addr: u16| dead.iter().any(|(lo, hi)| *lo <= addr && addr <= *hi);
    let mut dropped = 0usize;
    for callee in CALLEES {
        let jsr_rows: Vec<u16> = l
            .mentions
            .get(&callee.addr)
            .map(|rows| {
                rows.iter()
                    .filter(|(_, line)| line.mnemonic == "JSR")
                    .map(|(from, _)| *from)
                    .collect()
            })
            .unwrap_or_default();
        let mut calls: Vec<u16> = jsr_rows
            .iter()
            .copied()
            .filter(|from| !in_dead_copy(*from))
            .collect();
        dropped += jsr_rows.len() - calls.len();
        calls.sort_unstable();
        assert_eq!(
            calls.len(),
            callee.rom_calls,
            "{}: the listing should print {} `JSR ${:04X}` rows; it prints {} from {calls:?}",
            callee.name,
            callee.rom_calls,
            callee.addr,
            calls.len()
        );
        for site in &calls {
            let line = l.at(*site, callee.name);
            assert!(
                line.is("JSR", &format!("${:04X}", callee.addr)),
                "{}: ${:04X} should be a JSR into this entry, got `{} {}`",
                callee.name,
                site,
                line.mnemonic,
                line.operand
            );
            assert!(
                line.note.contains(callee.routine),
                "{}: the call at ${:04X} should be annotated with the routine it enters (`{}`): \
                 {:?}",
                callee.name,
                site,
                callee.routine,
                line.note
            );
        }
        let ours = standalone_matches(&fused, callee.name);
        assert_eq!(
            ours,
            callee.fused_calls,
            "{}: the fused layer should make {} calls with this name (the ROM makes {} `JSR`s into\
             ${:04X}{}) — it makes {ours}",
            callee.name,
            callee.fused_calls,
            callee.rom_calls,
            callee.addr,
            if callee.tail_note.is_empty() {
                String::new()
            } else {
                format!(", plus {}", callee.tail_note)
            }
        );
        if callee.fused_calls != callee.rom_calls {
            assert!(
                !callee.tail_note.is_empty(),
                "{}: this callee's fused count ({}) is not the ROM's JSR count ({}) and nothing \
                 explains the difference",
                callee.name,
                callee.fused_calls,
                callee.rom_calls
            );
        }
    }
    assert!(
        dropped > 0,
        "【P273a】's dead-copy filter is supposed to exclude at least one `JSR` row belonging to an          unreferenced copy (text_dup `$7303`-`$736B` reprints `JSR $7155`/`$718A`/`$719A`); it          excluded none, which means either the table lost its dead-copy rows or the copy moved —          either way the counts above are no longer measured the way this witness claims (spans:          {dead:?})"
    );
}

/// ★**The anti-regression tooth for the reader itself.** 【P279a】's registry grew past the point
/// where every name is a substring-free island: `DROP_PARA_ENTRY` is the tail of
/// `TRY_DROP_PARA_ENTRY`, and the count above reads with [`standalone_matches`] so the short name
/// is not charged with the long name's call. This witness pins the rule on sample text in both
/// directions — each name counts exactly once in the same sentence — and pins the border on every
/// shape a longer all-caps name is built from, so the reader cannot quietly rot back into a
/// substring scan.
#[test]
fn the_callee_count_reads_standalone_names_so_two_routines_do_not_share_one_call() {
    let sample = "jsr_abs(c, bus, DROP_PARA_ENTRY); jsr_abs(c, bus, TRY_DROP_PARA_ENTRY);";
    assert_eq!(
        standalone_matches(sample, "DROP_PARA_ENTRY"),
        1,
        "the short name must not count the tail inside the long name"
    );
    assert_eq!(
        standalone_matches(sample, "TRY_DROP_PARA_ENTRY"),
        1,
        "the long name counts its own use"
    );
    assert_eq!(
        sample.matches("DROP_PARA_ENTRY").count(),
        2,
        "the collision is real: the old substring reader would have read this sample as two calls"
    );
    // The border rule, one shape at a time: a name touching an upper-case letter, a digit, or an
    // underscore is part of a longer word, not a use of this one.
    assert_eq!(standalone_matches("DROP_PARA_ENTRYX", "DROP_PARA_ENTRY"), 0);
    assert_eq!(standalone_matches("XDROP_PARA_ENTRY", "DROP_PARA_ENTRY"), 0);
    assert_eq!(standalone_matches("DROP_PARA_ENTRY2", "DROP_PARA_ENTRY"), 0);
    assert_eq!(standalone_matches("2DROP_PARA_ENTRY", "DROP_PARA_ENTRY"), 0);
    assert_eq!(standalone_matches("_DROP_PARA_ENTRY", "DROP_PARA_ENTRY"), 0);
    assert_eq!(standalone_matches("DROP_PARA_ENTRY_", "DROP_PARA_ENTRY"), 0);
    // A name at either edge of the text, or between punctuation, is standalone.
    assert_eq!(standalone_matches("DROP_PARA_ENTRY", "DROP_PARA_ENTRY"), 1);
    assert_eq!(standalone_matches("DROP_PARA_ENTRY;", "DROP_PARA_ENTRY"), 1);
    assert_eq!(standalone_matches("(DROP_PARA_ENTRY", "DROP_PARA_ENTRY"), 1);
    assert_eq!(
        standalone_matches("DROP_PARA_ENTRY, DROP_PARA_ENTRY.", "DROP_PARA_ENTRY"),
        2
    );
    // The collision pair really travels in the registry together — the sample is not hypothetical.
    assert!(CALLEES
        .iter()
        .any(|callee| callee.name == "DROP_PARA_ENTRY"));
    assert!(CALLEES
        .iter()
        .any(|callee| callee.name == "TRY_DROP_PARA_ENTRY"));
}

/// The registry sentence a future reader actually has is the doc above the constant, so the count
/// and the section header have to live there, not only in this file.
#[test]
fn each_callees_registry_doc_cites_the_rom_call_count_it_must_match() {
    let reg = registry();
    for callee in CALLEES {
        let doc = doc_of(&reg, callee.name);
        let cited = format!("**{}** place", callee.rom_calls);
        assert!(
            doc.contains(&cited),
            "{}: the registry doc should cite the ROM's call count (`{}`); it says: {doc}",
            callee.name,
            cited
        );
        assert!(
            doc.contains(&format!(
                "── ${:04X}  {}  [{}] ──",
                callee.addr, callee.routine, callee.group
            )),
            "{}: the registry doc should quote the section header it takes the word from: {doc}",
            callee.name
        );
        assert!(
            doc.contains(&format!("${:04X}", callee.addr)),
            "{}: the registry doc should print the address itself, so the next reader can find \
             the listing line again: {doc}",
            callee.name
        );
    }
}

/// ★**The anti-regression tooth.** Every address the registry names used to be reachable as two
/// operand bytes, and 【P238a】 plus 【P239a】 converted 23 of the 86 this ruler found — so the
/// shape is still alive in
/// this file and a future edit can reach back for it. Nothing in the fused layer may spell a
/// **named** address little-endian as a byte pair, which is what the second ruler reports and
/// what `SPLIT_BUDGET` can only count, never name-check.
#[test]
fn a_named_address_never_comes_back_as_two_operand_bytes() {
    let reg = registry();
    let fused = fused_layer();
    const PREFIX: &str = "pub(crate) const ";
    const MIDDLE: &str = ": u16 = 0x";
    let mut scanned = 0usize;
    let mut offenders: Vec<String> = Vec::new();
    for raw in reg.lines() {
        let Some(head) = raw.trim().strip_prefix(PREFIX) else {
            continue;
        };
        let Some(at) = head.find(MIDDLE) else {
            continue;
        };
        let tail = &head[at + MIDDLE.len()..];
        let Some(hex) = tail.get(..4) else { continue };
        let Ok(value) = u16::from_str_radix(hex, 16) else {
            continue;
        };
        // Four digits and nothing else: a byte mask (`0x5c`) or a wide literal is not an address.
        if !tail[4..].starts_with(';') {
            continue;
        }
        scanned += 1;
        let (lo, hi) = (value as u8, (value >> 8) as u8);
        for pair in [
            format!("0x{lo:02X}, 0x{hi:02X}"),
            format!("0x{lo:02x}, 0x{hi:02x}"),
        ] {
            if fused.contains(&pair) {
                offenders.push(format!(
                    "{} (${value:04X}) is spelled {pair} again",
                    &head[..at]
                ));
            }
        }
    }
    // ★Anti-idle: the scan has to be looking at the registry, not at an empty iterator.
    assert!(
        scanned >= 130,
        "this witness read only {scanned} four-digit constants out of ram_map — the registry's \
         shape changed and the tooth above has gone blind"
    );
    assert!(
        offenders.is_empty(),
        "\u{2605}these addresses already have a name and are still spelled as operand bytes: \
         {offenders:?}\nname the callee and call it through jsr_abs instead"
    );
}

/// ★Both wrappers exist exactly once, and every call shape in this crate funnels through the one
/// `jsr_push` / `jsr_to` pair — a wrapper that grew its own inline push or its own `run_to` would
/// duplicate the bus sequence and the equivalence stream would stop covering the named half.
#[test]
fn the_two_wrappers_are_defined_once_and_share_one_bus_path() {
    let fused = fused_layer();
    for signature in ["fn jsr_abs<", "fn jsr_to_abs<"] {
        assert_eq!(
            fused.matches(signature).count(),
            1,
            "{signature} should be defined exactly once in the fused layer"
        );
    }
    let abs = body_of(&fused, "fn jsr_abs<");
    assert!(
        abs.contains("jsr_push(c, bus, addr as u8, (addr >> 8) as u8)"),
        "jsr_abs must push the address little-endian through jsr_push, which is the sequence the \
         equivalence stream measured: {abs}"
    );
    // ★【P238a】's own tooth T7 is why this asserts delegation instead of a body: a wrapper that
    // re-implemented push-run-compare here could drop the `run_to` and stay green, because the
    // equivalence stream enters through the callee rather than through this tail.
    let to_abs = body_of(&fused, "fn jsr_to_abs<");
    assert!(
        to_abs.contains("jsr_to(c, bus, addr as u8, (addr >> 8) as u8, ret)"),
        "jsr_to_abs must delegate to the jsr_to the stream already covers, spelling its address \
         little-endian, rather than copy the push-run-compare: {to_abs}"
    );
    assert!(
        !to_abs.contains("run_to("),
        "jsr_to_abs repeating run_to would re-create the copy 【P238a】 T7 proved unchecked: {to_abs}"
    );
}

/// ★**The arithmetic behind the one callee whose two counts differ.** `do_draw_score` is entered
/// by four ROM `JSR`s, yet the fused layer names it five times. The extra entry is not a fifth
/// `JSR`: it is the listing's own `DrawScore:` **trampoline** at `$5BDC` — `JSR $5C12` then `RTS`,
/// reached from exactly one place (`$5DE6`, the tail of `fire_shell`) by a `JMP`. This crate inlines
/// that block, so the fifth call is *this crate's* JSR, and this test is what stops the difference
/// from being read as a discrepancy in the ROM.
#[test]
fn the_draw_score_trampoline_explains_the_fifth_call() {
    let l = listing();
    let fused = fused_layer();
    let labels = l.labels.get(&DRAW_SCORE_TRAMPOLINE).unwrap_or_else(|| {
        panic!(
            "DRAW_SCORE_TRAMPOLINE exists because the listing labels ${:04X}; it no longer prints a \
             label there, so the name has lost the only word it was taken from",
            DRAW_SCORE_TRAMPOLINE
        )
    });
    assert!(
        labels.iter().any(|seen| seen == "DrawScore"),
        "the listing labels ${:04X} {labels:?}, not `DrawScore`",
        DRAW_SCORE_TRAMPOLINE
    );

    // The word ruler, with the one role word this shape needs. ★Not the equality ruler of
    // 【P235a】: the trampoline's own word is ours, because the block has no JSR of its own to name.
    let mut ours = words("DRAW_SCORE_TRAMPOLINE");
    let mut theirs = words("DrawScore");
    ours.sort_unstable();
    ours.dedup();
    theirs.sort_unstable();
    theirs.dedup();
    let extra: Vec<&str> = ours
        .iter()
        .filter(|word| !theirs.contains(word))
        .map(String::as_str)
        .collect();
    assert_eq!(
        extra,
        ["trampoline"],
        "DRAW_SCORE_TRAMPOLINE may add the role word `trampoline` to the listing's own words \
         ({ours:?} over {theirs:?}) and nothing else",
    );
    let missing: Vec<&str> = theirs
        .iter()
        .filter(|word| !ours.contains(word))
        .map(String::as_str)
        .collect();
    assert!(
        missing.is_empty(),
        "DRAW_SCORE_TRAMPOLINE lost a word the listing's label carries: {missing:?}"
    );

    // The ROM reaches it exactly once, by JMP, and the row's own note names the block.
    let mut jumps: Vec<u16> = l
        .mentions
        .get(&DRAW_SCORE_TRAMPOLINE)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JMP")
                .map(|(from, _)| *from)
                .collect()
        })
        .unwrap_or_default();
    jumps.sort_unstable();
    assert_eq!(
        jumps,
        vec![0x5DE6],
        "the listing should print exactly one `JMP ${:04X}`, at $5DE6",
        DRAW_SCORE_TRAMPOLINE
    );
    let row = l.at(0x5DE6, "the DrawScore trampoline's only in-edge");
    assert!(
        row.is("JMP", &format!("${:04X}", DRAW_SCORE_TRAMPOLINE)),
        "$5DE6 should be the JMP into the trampoline, got `{} {}`",
        row.mnemonic,
        row.operand
    );
    assert!(
        row.note.contains("DrawScore"),
        "the JMP at $5DE6 should be annotated with the label it enters: {:?}",
        row.note
    );

    // The fused layer's inlining: one named JMP, and immediately the block that label stands for.
    let needle = "jmp_abs(c, bus, DRAW_SCORE_TRAMPOLINE);";
    assert_eq!(
        fused.matches(needle).count(),
        1,
        "the fused layer should reach the trampoline exactly once, the way $5DE6 does"
    );
    let at = fused.find(needle).expect("the named jump");
    let after: Vec<&str> = fused[at + needle.len()..]
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .take(3)
        .collect();
    assert_eq!(
        after,
        [
            "jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);",
            "do_draw_score(c, bus);",
            "do_rts(c, bus, 0x60, 0x00);"
        ],
        "the trampoline is two instructions and a return: naming the jump means nothing unless the \
         block it lands in is the named callee's call and the RTS that hands back to it"
    );
}

/// ★**Nineteen return points on 【P232a】's ruler** (three from 【P240a】, three from 【P244a】, seven
/// from 【P245a】, four from 【P246a】, and two from 【P247a】): the calls that `explode_gun`,
/// `update_shells`, `update_shrapnel`, `test_shrp_hit_para`, `test_shrp_hit_flier`, `fire_shell`,
/// `test_para_shot`, `update_fliers` and the `draw_bomb` shell scan make themselves each leave a
/// landing byte, none of which the listing labels.
/// The ruler is the same one
/// 【P236a】/【P237a】 used — three-byte `JSR`, opcode `$20`, operand equal to the callee the section
/// header names, `addr == call_site + 3`, and the landing byte verbatim — and the last assertion is
/// the one that keeps the name honest: **no label here**, so the name claims only the call.
#[test]
fn each_label_less_return_point_sits_where_the_jsr_leaves_it() {
    let l = listing();
    let text = listing_text();
    for point in RETURNS.iter() {
        let call = l.at(point.call_site, point.name);
        assert_eq!(
            call.bytes.first(),
            Some(&0x20),
            "{}: ${:04X} must be a JSR (opcode $20) for a return point to exist there: {:?}",
            point.name,
            point.call_site,
            call.bytes
        );
        assert_eq!(
            call.bytes.len(),
            3,
            "{}: a JSR is three bytes; a wider instruction at ${:04X} moves the return",
            point.name,
            point.call_site
        );
        assert!(
            call.is("JSR", &format!("${:04X}", point.callee_addr)),
            "{}: ${:04X} should call ${:04X} (`{}`), got `{} {}`",
            point.name,
            point.call_site,
            point.callee_addr,
            point.callee,
            call.mnemonic,
            call.operand
        );
        assert_eq!(
            point.call_site + 3,
            point.addr,
            "{}: the return point of a three-byte JSR is the address + 3",
            point.name
        );
        assert!(
            text.contains(&format!(
                "── ${:04X}  {}  [",
                point.callee_addr, point.callee
            )),
            "{}: the callee ${:04X} should still be opened by a section header naming `{}` — \
             without that word this return point would name a routine nobody can look up",
            point.name,
            point.callee_addr,
            point.callee
        );
        let land = l.at(point.addr, point.name);
        assert!(
            land.is(point.landing.0, point.landing.1),
            "{}: ${:04X} should be `{} {}`, got `{} {}` — ★the landing byte is quoted from the \
             ROM; which call this return belongs to is said by the `JSR` above, not by what this \
             byte is worth",
            point.name,
            point.addr,
            point.landing.0,
            point.landing.1,
            land.mnemonic,
            land.operand
        );
        assert!(
            !l.labels.contains_key(&point.addr),
            "the listing now labels ${:04X} with {:?} — this name is ours and claims only which \
             call returns here, so switch it to the listing's word instead of leaving the two apart",
            point.addr,
            l.labels.get(&point.addr)
        );
    }
}

/// ★【P244a】's copy of the same guard for the second window: the shell loop's three return bytes
/// sit between `UpdateShells_NoColl` and `UpdateShells_DisableShell`, and both labels must still be
/// readable, or "no label at `$5F7D`/`$5F82`/`$5F91`" would be a statement about this reader.
#[test]
fn the_update_shells_window_still_prints_its_labels() {
    let l = listing();
    let mut kept: Vec<String> = l
        .labels
        .iter()
        .filter(|(addr, _)| (0x5F60..=0x5FBB).contains(*addr))
        .flat_map(|(_, seen)| seen.iter().cloned())
        .collect();
    kept.sort();
    kept.dedup();
    for label in ["UpdateShells_NoColl", "UpdateShells_DisableShell"] {
        assert!(
            kept.iter().any(|seen| seen == label),
            "the window $5F60-$5FBB should still print the label `{label}` — it prints {kept:?}, \\
             and if the reader lost labels then the three label-less shell returns are a statement \\
             about this file, not about the listing"
        );
    }
}

/// The guard that keeps the assertion above about the listing rather than about the reader: the
/// window these three bytes live in must still print its own two labels. ★Without this, a reader
/// that stopped collecting labels would make "no label at `$6C0E`/`$6C16`/`$6C30`" pass for free.
#[test]
fn the_explode_gun_window_still_prints_its_labels() {
    let l = listing();
    let mut kept: Vec<String> = l
        .labels
        .iter()
        .filter(|(addr, _)| (0x6C06..=0x6C30).contains(*addr))
        .flat_map(|(_, seen)| seen.iter().cloned())
        .collect();
    kept.sort();
    kept.dedup();
    for label in ["explode_gun", "ExplodeGun_SkipBaseErase"] {
        assert!(
            kept.iter().any(|seen| seen == label),
            "the window $6C06-$6C30 should still print the label `{label}` — it prints {kept:?}, \
             and if the reader lost labels then the three label-less return points above are a \
             statement about this file, not about the listing"
        );
    }
}

/// ★【P245a】's copy of the two guards above, for the six listing windows the seven new return
/// bytes sit in: each window must still print the two labels that bracket its byte, or "no label at
/// `$5525`/`$553E`…" would be a statement about **this reader** rather than about the listing.
/// ★Two labels serve two windows each (`TestShrpHitPara_Explode`, `TestParaShot_HitBody1_609B`), and
/// four windows end at a word that is not the return's own block: a neighbour routine's entry
/// (`test_shrp_hit_flier`, `update_shells`) or a data table (`colors_even`, `is_steerable`). The
/// claim is only that the reader still sees the words **around** the byte.
#[test]
fn the_p245a_windows_still_print_their_labels() {
    let l = listing();
    let cases: [(u16, u16, &[&str]); 6] = [
        (
            0x551E,
            0x5527,
            &["TestShrpHitPara_SkipZ", "TestShrpHitPara_Explode"],
        ),
        (
            0x5527,
            0x5552,
            &["TestShrpHitPara_Explode", "test_shrp_hit_flier"],
        ),
        (
            0x560B,
            0x5646,
            &["TestShrpHitPara_Clash_560B", "colors_even"],
        ),
        (0x5E7B, 0x5EAC, &["FireShell_SubPoint", "update_shells"]),
        (
            0x6070,
            0x609B,
            &["TestParaShot_SetSound", "TestParaShot_HitBody1_609B"],
        ),
        (
            0x609B,
            0x60AD,
            &["TestParaShot_HitBody1_609B", "is_steerable"],
        ),
    ];
    for (lo, hi, wanted) in cases {
        let range = lo..=hi;
        let mut kept: Vec<String> = l
            .labels
            .iter()
            .filter(|(addr, _)| range.contains(*addr))
            .flat_map(|(_, seen)| seen.iter().cloned())
            .collect();
        kept.sort();
        kept.dedup();
        for label in wanted.iter().copied() {
            assert!(
                kept.iter().any(|seen| seen == label),
                "the window ${lo:04X}-${hi:04X} should still print the label `{label}` — it prints \
                 {kept:?}, and if the reader lost its labels then the seven label-less return points \
                 of 【P245a】 are a statement about this file, not about the listing"
            );
        }
    }
}

/// ★【P246a】's copy of the window guard, for the three listing windows the four shrapnel landings
/// sit in. ★Two of the four share a window (`$535B`/`$5360` both between
/// `UpdateShrapnel_Loop_531D` and `UpdateShrapnel_NoColl`), and `UpdateShrapnel_NoColl` is itself
/// the label the **callee** of `$5370` sits under — the point again is only that the reader still
/// prints words around the byte, so "no label at `$5313`/`$5373`/`$535B`/`$5360`" stays a statement
/// about the listing.
#[test]
fn the_p246a_shrapnel_windows_still_print_their_labels() {
    let l = listing();
    let cases: [(u16, u16, &[&str]); 3] = [
        (
            0x52F2,
            0x531D,
            &["UpdateShrapnel_Loop_52F2", "UpdateShrapnel_Loop_531D"],
        ),
        (
            0x531D,
            0x5362,
            &["UpdateShrapnel_Loop_531D", "UpdateShrapnel_NoColl"],
        ),
        (
            0x5362,
            0x53A7,
            &["UpdateShrapnel_NoColl", "UpdateShrapnel_NotNeg"],
        ),
    ];
    for (lo, hi, wanted) in cases {
        let range = lo..=hi;
        let mut kept: Vec<String> = l
            .labels
            .iter()
            .filter(|(addr, _)| range.contains(*addr))
            .flat_map(|(_, seen)| seen.iter().cloned())
            .collect();
        kept.sort();
        kept.dedup();
        for label in wanted.iter().copied() {
            assert!(
                kept.iter().any(|seen| seen == label),
                "the window ${lo:04X}-${hi:04X} should still print the label `{label}` — it prints \
                 {kept:?}, and if the reader lost its labels then the four label-less shrapnel \
                 returns of 【P246a】 are a statement about this file, not about the listing"
            );
        }
    }
}

/// Provenance and use, together: the fused layer must hand each of these names to **the** call the
/// ROM shows (never to another), no byte pair may survive where the return used to be spelled, and
/// the registry doc above the constant must cite the call site, the landing instruction, and the
/// callee — because that doc is the only thing a future reader has.
#[test]
fn the_fused_layer_hands_each_return_point_to_the_call_it_belongs_to() {
    let fused = fused_uses();
    let reg = registry();
    // ★【P248a】: the five header-less landings ride this ruler too — every claim it makes is about
    // the call and the doc, none of it about a section header.
    for point in RETURNS.iter().chain(HELPER_RETURNS.iter()) {
        assert_eq!(
            fused.matches(point.name).count(),
            1,
            "{}: the fused layer should use this name exactly once, on the call that returns here",
            point.name
        );
        // ★【P244a】: compared with whitespace removed, because one of these calls is long enough
        // that `cargo fmt` breaks its argument list across lines — and a formatter rewrites the
        // spacing inside the parentheses too. The claim is about the arguments the call passes, not
        // about where rustfmt chose to break; a false match would need the same four arguments
        // written in the same order somewhere else, and the count above pins each name to one use.
        // ★And one step further: a broken argument list keeps the trailing comma rustfmt adds, so
        // `,)` is folded back to `)` — the two spellings are the same call, and the needle is
        // written the way a single-line call reads.
        let packed: String = fused
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .collect::<String>()
            .replace(",)", ")");
        let want: String = point
            .needle
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .collect();
        assert!(
            packed.contains(&want),
            "{}: the fused call should read `{}`",
            point.name,
            point.needle
        );
        let spelled = format!("0x{:04X}", point.addr);
        assert!(
            !fused.contains(&spelled),
            "{}: ${:04X} should now travel as this name, still spelled as `{spelled}` somewhere \
             above",
            point.name,
            point.addr
        );
        let doc = doc_of(&reg, point.name);
        assert!(
            doc.contains(&format!("${:04X}", point.call_site)),
            "{}: the doc should cite the JSR at ${:04X} this name returns from: {doc}",
            point.name,
            point.call_site
        );
        assert!(
            doc.contains(point.callee),
            "{}: the doc should name the callee `{}` whose call this returns from: {doc}",
            point.name,
            point.callee
        );
        assert!(
            doc.contains(&format!("${:04X}", point.addr)),
            "{}: the doc should print the byte itself: {doc}",
            point.name
        );
    }
}

/// ★**The second entry into one routine** (【P241a】). `$4BCB` and `$4BE0` are two ways into
/// `draw_para_no_chute`: the body entry takes four `INX` first, loads the row/lo pair, and
/// `EOR #$08`; the chute entry skips the four `INX`, loads the same table pair for the row its
/// caller left `X` on, and `EOR #$1C`. ★The listing marks the second way with only `L_4BE0:` — the
/// disassembler's synthetic "a branch target lives here", not a word — so the word ruler of
/// 【P233a】 cannot run here. What runs instead is four machine facts, one of our own:
/// 1. both entries load the **same** `hires_addr_hi` table with the same addressing, so the second
///    one is an entry into that routine and not a neighbour;
/// 2. the two first page-write masks differ (`#$08` vs `#$1C`) — ★the byte that says they draw
///    different parts of the same sprite, which is the whole reason two entries exist;
/// 3. the routine table books the routine as `$4BCB`–`$4C32`, so `$4BE0` starts **no** row of its
///    own (naming it must not pretend it is a routine start);
/// 4. the ROM's `JSR`s into it are exactly the two pass sites the table's own range covers;
/// 5. ★our layer already names both of its return points `…_CHUTE_RETURN`, so the role word in our
///    constant is corroborated by this crate's own oldest evidence about these two calls.
#[test]
fn the_para_sprite_routines_second_entry_is_named_by_role() {
    let l = listing();
    let text = listing_text();
    let body_entry = 0x4BCBu16;
    assert_eq!(
        DRAW_PARA_CHUTE_ENTRY, 0x4BE0,
        "every address below is written out by hand, so the constant this witness is about has to \
         be the address they were read against"
    );

    // 1. same table, same addressing: the body entry loads it right after its four INX, the
    //    chute entry loads it as the first thing it does.
    for (addr, asked) in [
        (body_entry + 4, "the body entry's row load"),
        (0x4BE0, "the chute entry"),
    ] {
        let line = l.at(addr, "DRAW_PARA_CHUTE_ENTRY");
        assert!(
            line.mnemonic == "LDA"
                && line.operand.contains("$4D5E")
                && line.operand.ends_with(",X"),
            "{asked}: expected the `hires_addr_hi` table load `LDA $4D5E,X` at ${addr:04X}, got \
             `{} {}`",
            line.mnemonic,
            line.operand
        );
    }

    // 2. the masks differ, and they are the first thing each entry writes back.
    //    $4BDB is the body entry's first page write-back, $4BEC the chute entry's.
    for (addr, mask) in [(0x4BDB, "#$08"), (0x4BEC, "#$1C")] {
        let line = l.at(addr, "DRAW_PARA_CHUTE_ENTRY");
        assert!(
            line.is("EOR", mask),
            "the entry's first page mask at ${addr:04X} should be `EOR {mask}` — that byte is what \
             distinguishes the two entries, got `{} {}`",
            line.mnemonic,
            line.operand
        );
    }

    // 3. no table row starts here; the routine is booked from $4BCB.
    assert!(
        !text.contains("| `$4BE0` |"),
        "the routine table now books a row starting at `$4BE0` — if the listing has come to call \
         this a routine of its own, this constant should carry its word instead of a role"
    );
    assert!(
        text.contains("| `$4BCB` | `$4C32` | para | `draw_para_no_chute` |"),
        "the row that owns `$4BE0` (the `$4BCB`–`$4C32` range) should still be printed"
    );

    // 4. the listing's only label here is synthetic, and the ROM calls in exactly twice.
    let labels = l.labels.get(&0x4BE0).cloned().unwrap_or_default();
    assert_eq!(
        labels,
        vec![format!("L_{:04X}", 0x4BE0u16)],
        "★the only label the listing prints at `$4BE0` should be its synthetic `L_4BE0:` — this \
         name is a role, and it stops being one the moment the listing has a word of its own here"
    );
    let mut calls: Vec<u16> = l
        .mentions
        .get(&0x4BE0)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JSR")
                .map(|(from, _)| *from)
                .collect()
        })
        .unwrap_or_default();
    calls.sort_unstable();
    assert_eq!(
        calls,
        vec![0x4B8E, 0x4BAB],
        "the ROM should call `$4BE0` from the two pass sites only (one in the erase pass, one in \
         the draw pass); it prints {calls:?}"
    );

    // 5. our layer: two named calls, both returning at a name that already says CHUTE, and no
    // byte pair left behind.
    let fused = fused_layer();
    let uses = fused_uses();
    assert_eq!(
        uses.matches("DRAW_PARA_CHUTE_ENTRY").count(),
        2,
        "the fused layer should call this entry exactly as often as the ROM does"
    );
    assert!(
        !fused.contains("0xE0, 0x4B") && !fused.contains("0xe0, 0x4b"),
        "`$4BE0` should now travel as DRAW_PARA_CHUTE_ENTRY, still spelled as operand bytes above"
    );
    let lines: Vec<&str> = fused.lines().collect();
    let paired: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim() == "jsr_abs(c, bus, DRAW_PARA_CHUTE_ENTRY);")
        .filter(|(i, _)| {
            lines[(*i + 1)..]
                .iter()
                .take(2)
                .any(|next| next.contains("CHUTE"))
        })
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        paired.len(),
        2,
        "each named call should be followed by a `run_to` whose return point already carries the \
         word `CHUTE` — that is this crate's own older evidence for which entry these two calls are"
    );

    let doc = doc_of(&registry(), "DRAW_PARA_CHUTE_ENTRY");
    for cite in ["**2** place", "$4BE0", "L_4BE0", "$4BCB"] {
        assert!(
            doc.contains(cite),
            "the registry doc should cite {cite} — the synthetic label and the routine the entry \
             belongs to are the only way a later reader can re-find this: {doc}"
        );
    }
}

/// ★**A routine whose only way in is a tail jump** (【P242a】). `$4C32 draw_para_body` has a label,
/// a routine-table row, and a section header — everything 【P233a】's ruler needs — but the `JSR`
/// ruler of 【P238a】 cannot speak about it, because ★the ROM never `JSR`s into it: its entire
/// incoming traffic is `$4BDD JMP $4C32`, the last instruction of `draw_para_no_chute`. That has two
/// consequences this witness turns into assertions: there is **no return point** to name here (a
/// tail jump leaves none, so 【P240a】's ruler must not be reached for), and the fused layer owes
/// exactly one `jmp_abs`, sitting where the ROM's jump sits — at the tail of the modelled
/// `draw_para_no_chute`, not in the middle of it.
#[test]
fn the_tail_jump_entry_is_named_from_the_jump_that_is_its_only_way_in() {
    let l = listing();
    let text = listing_text();
    let fused = fused_layer();
    let uses = fused_calls();
    let name = "DRAW_PARA_BODY_ENTRY";
    assert_eq!(
        DRAW_PARA_BODY_ENTRY, 0x4C32,
        "every address below is written out by hand, so the constant this witness is about has to be          the address they were read against"
    );

    // the routine's own three printings, same as any entry.
    assert!(
        text.contains("| `$4C32` | `$4CE6` | para | `draw_para_body` |"),
        "the routine table should still book `$4C32`–`$4CE6` as `draw_para_body`"
    );
    assert!(
        text.contains("── $4C32  draw_para_body  [para] ──"),
        "the section header for `draw_para_body` should still be printed"
    );
    let labels = l.labels.get(&0x4C32).cloned().unwrap_or_default();
    assert!(
        labels.iter().any(|seen| seen == "draw_para_body"),
        "the listing should label `$4C32` with its routine name; it prints {labels:?}"
    );
    let mut ours = words(name);
    let mut theirs = words("draw_para_body");
    ours.sort_unstable();
    ours.dedup();
    theirs.sort_unstable();
    theirs.dedup();
    let extra: Vec<&str> = ours
        .iter()
        .filter(|word| !theirs.contains(word))
        .map(String::as_str)
        .collect();
    assert_eq!(
        extra,
        ["entry"],
        "this name may add the role word `entry` and nothing else to the listing's own words"
    );

    // ★the machine's whole incoming traffic: one JMP, from the tail of the routine that owns $4BDD.
    let mut inbound: Vec<(u16, String)> = l
        .mentions
        .get(&0x4C32)
        .map(|rows| {
            rows.iter()
                .map(|(from, line)| (*from, line.mnemonic.clone()))
                .collect()
        })
        .unwrap_or_default();
    inbound.sort_unstable();
    assert_eq!(
        inbound,
        vec![(0x4BDD, "JMP".to_string())],
        "★`$4C32` should be reachable in the listing by exactly one row — the tail `JMP` at `$4BDD`; \
         any extra row (a `JSR`, or a second jump) changes what this name is allowed to claim"
    );
    let jump = l.at(0x4BDD, name);
    assert!(
        jump.is("JMP", "$4C32"),
        "`$4BDD` should be `JMP $4C32`, got `{} {}`",
        jump.mnemonic,
        jump.operand
    );
    assert!(
        jump.note.contains("draw_para_body"),
        "the jump row should still name where it jumps: {jump:?}"
    );

    // our side: one jmp_abs, and it is the last thing the modelled body entry does.
    assert_eq!(
        uses.matches(name).count(),
        1,
        "the fused layer should mirror the ROM's single tail jump exactly once"
    );
    assert!(
        fused.contains("jmp_abs(c, bus, DRAW_PARA_BODY_ENTRY);"),
        "the fused layer should reach this entry through the name"
    );
    assert!(
        !fused.contains("0x32, 0x4C") && !fused.contains("0x32, 0x4c"),
        "`$4C32` should not come back as an operand-byte pair"
    );
    let body = body_of(&fused, "fn draw_para_no_chute");
    let tail = body
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty() && line.trim() != "}")
        .unwrap_or_default()
        .trim()
        .to_string();
    assert_eq!(
        tail,
        "jmp_abs(c, bus, DRAW_PARA_BODY_ENTRY);",
        "★the jump should sit where the ROM's does — at the **tail** of `draw_para_no_chute`, since \
         that is what makes it a tail jump into another routine rather than a call site"
    );

    let doc = doc_of(&registry(), name);
    for cite in ["$4C32", "draw_para_body", "$4BDD JMP $4C32"] {
        assert!(
            doc.contains(cite),
            "the registry doc should cite {cite} — for a tail-jump entry the jump row is the only \
             provenance a later reader has: {doc}"
        );
    }
}

/// ★【P247a】's copy of the window guard, for the two listing windows the flier and bomb landings
/// sit in. ★Each window is bounded by labels the listing really prints — `UpdateFliers_NoInc_62E7`
/// / `UpdateFliers_Leftward` straddle `$6301`→`$6304`, `DrawBomb_Loop_6AE2` / `DrawBomb_NextShell`
/// straddle `$6B09`→`$6B0C` — and neither landing byte carries a label of its own. The point is
/// again only that the reader still prints words *around* the byte, so "no label at `$6304`/`$6B0C`"
/// stays a statement about the listing rather than about this file.
#[test]
fn the_p247a_flier_and_bomb_windows_still_print_their_labels() {
    let l = listing();
    let cases: [(u16, u16, &[&str]); 2] = [
        (
            0x62E7,
            0x631B,
            &["UpdateFliers_NoInc_62E7", "UpdateFliers_Leftward"],
        ),
        (
            0x6AE2,
            0x6B0F,
            &["DrawBomb_Loop_6AE2", "DrawBomb_NextShell"],
        ),
    ];
    for (lo, hi, wanted) in cases {
        let range = lo..=hi;
        let mut kept: Vec<String> = l
            .labels
            .iter()
            .filter(|(addr, _)| range.contains(*addr))
            .flat_map(|(_, seen)| seen.iter().cloned())
            .collect();
        kept.sort();
        kept.dedup();
        for label in wanted.iter().copied() {
            assert!(
                kept.iter().any(|seen| seen == label),
                "the window ${lo:04X}-${hi:04X} should still print the label `{label}` — it prints \
                 {kept:?}, and if the reader lost its labels then the two label-less flier/bomb \
                 returns of 【P247a】 are a statement about this file, not about the listing"
            );
        }
    }
}

/// ★**The header-less five, on the same five machine questions** (【P248a】). Everything
/// [`each_label_less_return_point_sits_where_the_jsr_leaves_it`] asks is asked here, except the one
/// question these two entries cannot answer — a section header at the callee. What replaces it is
/// the weaker but still checkable half: ★the **owning** routine's header still prints, so the role
/// word "the erase-pass bitmap of `update_shrapnel`" still points at something the listing books.
#[test]
fn the_header_less_return_points_still_get_a_full_ruler() {
    let l = listing();
    let text = listing_text();
    for point in HELPER_RETURNS.iter() {
        let call = l.at(point.call_site, point.name);
        assert_eq!(
            call.bytes.first(),
            Some(&0x20),
            "{}: ${:04X} must be a JSR (opcode $20) for a return point to exist there: {:?}",
            point.name,
            point.call_site,
            call.bytes
        );
        assert_eq!(
            call.bytes.len(),
            3,
            "{}: a JSR is three bytes; a wider instruction at ${:04X} moves the return",
            point.name,
            point.call_site
        );
        assert!(
            call.is("JSR", &format!("${:04X}", point.callee_addr)),
            "{}: ${:04X} should call ${:04X} (`{}`), got `{} {}`",
            point.name,
            point.call_site,
            point.callee_addr,
            point.callee,
            call.mnemonic,
            call.operand
        );
        assert_eq!(
            point.call_site + 3,
            point.addr,
            "{}: the return point of a three-byte JSR is the address + 3",
            point.name
        );
        let land = l.at(point.addr, point.name);
        assert!(
            land.is(point.landing.0, point.landing.1),
            "{}: ${:04X} should be `{} {}`, got `{} {}`",
            point.name,
            point.addr,
            point.landing.0,
            point.landing.1,
            land.mnemonic,
            land.operand
        );
        assert!(
            !l.labels.contains_key(&point.addr),
            "the listing now labels ${:04X} with {:?} — this name is ours and claims only which \
             call returns here, so switch it to the listing's word instead of leaving the two apart",
            point.addr,
            l.labels.get(&point.addr)
        );
    }
    // ★The stand-in for the header the callee cannot show: the routine that **books** these bytes is
    // still opened by its own header, which is what makes a role word like "the erase-pass bitmap"
    // or "the `$5460` gate" something a later reader can look up.
    for (addr, word) in [
        (0x52EEu16, "update_shrapnel"),
        (0x5420, "draw_shrap_frag"),
        (0x5491, "test_shrp_hit_para"),
        (0x5552, "test_shrp_hit_flier"),
    ] {
        assert!(
            text.contains(&format!("── ${addr:04X}  {word}  [")),
            "the routine that books `${addr:04X}` (`{word}`) should still be opened by a section \
             header — the five 【P248a】 return points have no header of their own, so this is the \
             only lookup left to them"
        );
    }
}

/// ★**A shared helper the routine table never booked** (【P248a】). `$5402` is called from four
/// places in three different routines, so it is a helper rather than 【P241a】's second way into a
/// routine — and yet the listing gives it nothing but `L_5402:`, ★while the byte immediately before
/// it carries `update_shrapnel`'s own labelled `UpdateShrapnel_Return`. One byte apart, and that is
/// the whole claim: the table books `$52EE`–`$5420` as one routine, and this helper lives in its
/// shadow. Seven facts, machine first:
/// 1. the synthetic label at `$5402`, the real one at `$5401`;
/// 2. no table row starts here, and the row that owns it still prints;
/// 3. ★it takes its argument in zero page — `LDA $86` first, and each of the four callers writes
///    `$86` two bytes before its `JSR`;
/// 4. exactly four `JSR` rows, sitting in **three** different booked routines;
/// 5. it writes the sprite buffer `$76,X`, which `draw_shrap_frag` reads back at `$5447`;
/// 6. ★it has a real label **inside** itself (`UpdateShrapnel_Loop_5417`) and none at its own entry;
/// 7. our layer names the entry four times, leaves no operand pair, and the doc cites the count.
#[test]
fn the_shrapnel_bitmaps_shared_helper_entry_is_named_by_role() {
    let l = listing();
    let text = listing_text();
    let entry = 0x5402u16;
    assert_eq!(
        GET_SHRAPNEL_BITMAP_ENTRY, entry,
        "every address below is written out by hand, so the constant this witness is about has to \
         be the address they were read against"
    );

    // 1. synthetic here, real one byte earlier.
    assert_eq!(
        l.labels.get(&entry).cloned().unwrap_or_default(),
        vec!["L_5402".to_string()],
        "★the only label the listing prints at `$5402` should be its synthetic `L_5402:` — this \
         name is a role, and it stops being one the moment the listing has a word of its own here"
    );
    assert!(
        l.labels
            .get(&(entry - 1))
            .map(|seen| seen.iter().any(|word| word == "UpdateShrapnel_Return"))
            .unwrap_or(false),
        "`$5401` should carry `update_shrapnel`'s own `UpdateShrapnel_Return` — ★one byte separates \
         the end of that routine from a helper nobody booked, and if the listing stops printing \
         that, the shadow this name lives in has changed shape"
    );

    // 2. no table row of its own; the row that owns it still prints.
    assert!(
        !text.contains("| `$5402` |"),
        "the routine table now books a row starting at `$5402` — if the listing has come to call \
         this a routine of its own, this constant should carry its word instead of a role"
    );
    assert!(
        text.contains("| `$52EE` | `$5420` | shrapnel | `update_shrapnel` |"),
        "the row that owns `$5402` (the `$52EE`–`$5420` range) should still be printed"
    );

    // 3. the argument travels in zero page.
    assert!(
        l.at(entry, "GET_SHRAPNEL_BITMAP_ENTRY").is("LDA", "$86"),
        "the helper's first instruction should read its argument out of `$86`, got `{} {}`",
        l.at(entry, "GET_SHRAPNEL_BITMAP_ENTRY").mnemonic,
        l.at(entry, "GET_SHRAPNEL_BITMAP_ENTRY").operand
    );

    // 4. four JSR rows, in three booked routines.
    let mut calls: Vec<u16> = l
        .mentions
        .get(&entry)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JSR")
                .map(|(from, _)| *from)
                .collect()
        })
        .unwrap_or_default();
    calls.sort_unstable();
    assert_eq!(
        calls,
        vec![0x52FF, 0x533E, 0x554D, 0x5641],
        "the ROM should call `$5402` from the two shrapnel passes and the two hit tails, and \
         nothing else; it prints {calls:?}"
    );
    for site in calls.iter().copied() {
        let store = l.at(site - 2, "GET_SHRAPNEL_BITMAP_ENTRY");
        assert!(
            store.is("STA", "$86"),
            "`${site:04X} JSR $5402` should be preceded by `STA $86` at ${:04X} — the argument is \
             zero page, so a caller that stopped staging it would make this helper read a stale \
             status; the listing shows `{} {}`",
            site - 2,
            store.mnemonic,
            store.operand
        );
    }
    let owners: Vec<&str> = calls
        .iter()
        .map(|site| {
            if *site < 0x5420 {
                "update_shrapnel"
            } else if *site < 0x5552 {
                "test_shrp_hit_para"
            } else {
                "test_shrp_hit_flier"
            }
        })
        .collect();
    let mut distinct = owners.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct,
        vec!["test_shrp_hit_flier", "test_shrp_hit_para", "update_shrapnel"],
        "★the four calls should be spread over **three** booked routines ({owners:?}) — that spread \
         is what makes `$5402` a shared helper rather than a second entry into one of them"
    );

    // 5. the buffer it stages is the buffer the drawing routine reads.
    assert!(
        l.at(0x5419, "GET_SHRAPNEL_BITMAP_ENTRY").is("STA", "$76,X"),
        "the helper should copy its ten bytes down through `STA $76,X`, got `{} {}`",
        l.at(0x5419, "GET_SHRAPNEL_BITMAP_ENTRY").mnemonic,
        l.at(0x5419, "GET_SHRAPNEL_BITMAP_ENTRY").operand
    );
    assert!(
        l.at(0x5447, "GET_SHRAPNEL_BITMAP_ENTRY").is("LDA", "$76,X"),
        "`draw_shrap_frag` should read that same buffer back at `$5447 LDA $76,X`, got `{} {}`",
        l.at(0x5447, "GET_SHRAPNEL_BITMAP_ENTRY").mnemonic,
        l.at(0x5447, "GET_SHRAPNEL_BITMAP_ENTRY").operand
    );

    // 6. a booked-looking label inside, none at the entry.
    assert!(
        l.labels
            .get(&0x5417)
            .map(|seen| seen.iter().any(|word| word == "UpdateShrapnel_Loop_5417"))
            .unwrap_or(false),
        "★the helper's own copy loop carries a real label (`UpdateShrapnel_Loop_5417`) while its \
         entry carries only a synthetic one — that asymmetry is the disassembler's own evidence \
         that it walked these bytes as part of `update_shrapnel`"
    );

    // 7. our layer.
    let fused = fused_layer();
    assert_eq!(
        fused_uses().matches("GET_SHRAPNEL_BITMAP_ENTRY").count(),
        4,
        "the fused layer should call this entry exactly as often as the ROM does"
    );
    assert!(
        !fused.contains("0x02, 0x54") && !fused.contains("0x02, 0x54;"),
        "`$5402` should now travel as GET_SHRAPNEL_BITMAP_ENTRY, still spelled as operand bytes above"
    );
    assert!(
        !fused.contains("0x5402"),
        "the four-digit spelling of `$5402` should be gone from the fused layer too"
    );
    let doc = doc_of(&registry(), "GET_SHRAPNEL_BITMAP_ENTRY");
    for cite in ["**4** place", "$5402", "L_5402", "$52EE"] {
        assert!(
            doc.contains(cite),
            "the registry doc should cite {cite} — the call count, the synthetic label and the \
             routine whose range books it are the only way a later reader can re-find this: {doc}"
        );
    }
}

/// ★**The same routine's second entry, which asks instead of drawing** (【P248a】). `$5460` is the
/// gate entry of `draw_shrap_frag`, booked nowhere, printed only as `L_5460:`. What makes it the
/// *same routine* is the walk — the same `hires_addr_hi`/`hires_addr_lo` row pair, the same `CPX
/// #$0A` bound — and what makes it a *different question* is everything that touches the page:
/// 1. synthetic label, no table row, owning row still printed;
/// 2. ★both entries load the same two row tables with the same addressing;
/// 3. both stop at the same ten-byte bound;
/// 4. ★the drawing entry masks with the parity colours and **writes** the page; this one masks
///    `#$7F`, **reads** the page, and branches out on ink;
/// 5. ★the answer travels in the carry: walking off the end leaves C set, ink runs `$548F CLC`, and
///    the caller's landing byte `$534D BCS $5362` is the consumer;
/// 6. one `JSR` in the ROM, one named call in our layer, and the doc cites the count.
#[test]
fn the_draw_shrap_frags_gate_entry_is_named_by_role() {
    let l = listing();
    let text = listing_text();
    let gate = 0x5460u16;
    assert_eq!(
        SHRAP_FRAG_GATE_ENTRY, gate,
        "every address below is written out by hand, so the constant this witness is about has to \
         be the address they were read against"
    );

    // 1. booked nowhere, labelled by nothing.
    assert_eq!(
        l.labels.get(&gate).cloned().unwrap_or_default(),
        vec!["L_5460".to_string()],
        "★the only label the listing prints at `$5460` should be its synthetic `L_5460:`"
    );
    assert!(
        !text.contains("| `$5460` |"),
        "the routine table now books a row starting at `$5460` — if the listing has come to call \
         this a routine of its own, this constant should carry its word instead of a role"
    );
    assert!(
        text.contains("| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` |"),
        "the row that owns `$5460` (the `$5420`–`$5491` range) should still be printed"
    );

    // 2. same row tables, same addressing, from both entries.
    for table in ["$4D5E", "$4E1E"] {
        for (addr, asked) in [
            (0x5439u16, "the drawing entry"),
            (0x543E, "the drawing entry"),
            (0x5468u16, "the gate entry"),
            (0x546D, "the gate entry"),
        ] {
            let line = l.at(addr, "SHRAP_FRAG_GATE_ENTRY");
            let want_hi = table == "$4D5E";
            let is_hi = matches!(addr, 0x5439 | 0x5468);
            if want_hi != is_hi {
                continue;
            }
            assert!(
                line.mnemonic == "LDA"
                    && line.operand.contains(table)
                    && line.operand.ends_with(",X"),
                "{asked}: expected the `{table}` row load at ${addr:04X}, got `{} {}`",
                line.mnemonic,
                line.operand
            );
        }
    }

    // 3. the same ten-byte bound.
    for (addr, asked) in [(0x545Bu16, "the drawing entry"), (0x548A, "the gate entry")] {
        assert!(
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").is("CPX", "#$0A"),
            "{asked} should stop at `CPX #$0A` at ${addr:04X} — the walk is what makes these two \
             entries one routine, got `{} {}`",
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").mnemonic,
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").operand
        );
    }

    // 4. what each entry does to the page.
    for (addr, mn, op) in [
        (0x5449u16, "AND", "$8D"),
        (0x544B, "EOR", "($80),Y"),
        (0x544D, "STA", "($80),Y"),
    ] {
        assert!(
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").is(mn, op),
            "the drawing entry should hold `{mn} {op}` at ${addr:04X} — ★it is the writer, the gate \
             is not; the listing prints `{} {}`",
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").mnemonic,
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").operand
        );
    }
    for (addr, mn, op) in [
        (0x5478u16, "AND", "#$7F"),
        (0x547A, "AND", "($80),Y"),
        (0x547C, "BNE", "$548F"),
    ] {
        assert!(
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").is(mn, op),
            "the gate entry should hold `{mn} {op}` at ${addr:04X} — ★it only asks the page, it \
             never writes it; the listing prints `{} {}`",
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").mnemonic,
            l.at(addr, "SHRAP_FRAG_GATE_ENTRY").operand
        );
    }

    // 5. the carry contract, read at both ends.
    assert!(
        l.at(0x548C, "SHRAP_FRAG_GATE_ENTRY").is("BCC", "$5464"),
        "walking off the ten bytes should leave the gate by falling through with C set (the loop \
         back-edge is `BCC $5464`), got `{} {}`",
        l.at(0x548C, "SHRAP_FRAG_GATE_ENTRY").mnemonic,
        l.at(0x548C, "SHRAP_FRAG_GATE_ENTRY").operand
    );
    assert!(
        l.at(0x548F, "SHRAP_FRAG_GATE_ENTRY").is("CLC", "")
            && l.at(0x5490, "SHRAP_FRAG_GATE_ENTRY").is("RTS", ""),
        "the ink exit should be `CLC`/`RTS` — ★the answer is the carry, not a byte",
    );
    assert!(
        l.at(UPDATE_SHRAPNEL_GATE_RETURN, "SHRAP_FRAG_GATE_ENTRY").is("BCS", "$5362"),
        "★the caller reads that carry at `$534D`: `BCS $5362` skips the collision tail when the gate \
         is shut, got `{} {}`",
        l.at(UPDATE_SHRAPNEL_GATE_RETURN, "SHRAP_FRAG_GATE_ENTRY").mnemonic,
        l.at(UPDATE_SHRAPNEL_GATE_RETURN, "SHRAP_FRAG_GATE_ENTRY").operand
    );

    // 6. one JSR in the ROM, one named call in our layer.
    let mut calls: Vec<u16> = l
        .mentions
        .get(&gate)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JSR")
                .map(|(from, _)| *from)
                .collect()
        })
        .unwrap_or_default();
    calls.sort_unstable();
    assert_eq!(
        calls,
        vec![0x534A],
        "the ROM should call `$5460` from `update_shrapnel`'s draw pass only; it prints {calls:?}"
    );
    let fused = fused_layer();
    assert_eq!(
        fused_uses().matches("SHRAP_FRAG_GATE_ENTRY").count(),
        1,
        "the fused layer should call the gate exactly as often as the ROM does"
    );
    assert!(
        !fused.contains("0x60, 0x54") && !fused.contains("0x5460"),
        "`$5460` should now travel as SHRAP_FRAG_GATE_ENTRY, with no operand pair or four-digit \
         spelling left above"
    );
    let doc = doc_of(&registry(), "SHRAP_FRAG_GATE_ENTRY");
    for cite in ["**1** place", "$5460", "L_5460", "$5420"] {
        assert!(
            doc.contains(cite),
            "the registry doc should cite {cite} — the single call site, the synthetic label and the \
             routine whose range books it are the only way a later reader can re-find this: {doc}"
        );
    }
}

/// ★【P248a】's copy of the label-window guard: five landings carry no label, and four of those \
/// claims are "the labels **around** this byte still print". If the reader lost its labels, every
/// one of those claims would be a statement about this file instead of about the listing.
#[test]
fn the_p248a_shrapnel_windows_still_print_their_labels() {
    let l = listing();
    let cases: [(u16, u16, &[&str]); 4] = [
        (
            0x52F2,
            0x531D,
            &["UpdateShrapnel_Loop_52F2", "UpdateShrapnel_Loop_531D"],
        ),
        (
            0x531D,
            0x5362,
            &["UpdateShrapnel_Loop_531D", "UpdateShrapnel_NoColl"],
        ),
        (
            0x5527,
            0x5552,
            &["TestShrpHitPara_Explode", "test_shrp_hit_flier"],
        ),
        (
            0x560B,
            0x5646,
            &["TestShrpHitPara_Clash_560B", "colors_even"],
        ),
    ];
    for (lo, hi, wanted) in cases {
        let range = lo..=hi;
        let mut kept: Vec<String> = l
            .labels
            .iter()
            .filter(|(addr, _)| range.contains(*addr))
            .flat_map(|(_, seen)| seen.iter().cloned())
            .collect();
        kept.sort();
        kept.dedup();
        for label in wanted.iter().copied() {
            assert!(
                kept.iter().any(|seen| seen == label),
                "the window ${lo:04X}-${hi:04X} should still print the label `{label}` — it prints \
                 {kept:?}, and if the reader lost its labels then the five label-less shrapnel \
                 bitmap/gate returns of 【P248a】 are a statement about this file, not about the \
                 listing"
            );
        }
    }
}
