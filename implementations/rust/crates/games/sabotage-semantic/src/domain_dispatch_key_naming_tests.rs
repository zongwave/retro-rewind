//! 【P243a】/【P244a】witnesses for the **dispatch keys** — the arms of `dispatch`'s `match c.pc`, which say
//! "pc equals this routine's entry, so run that routine". ★Twelve of them were still spelled as
//! four hex digits even though [`crate::ram_map`] already carried a constant for the very same
//! address, so this batch spent **no new names** and still took 【P238a】's four-digit ruler from
//! 211 to 199 — the largest single drop since that ledger opened.
//!
//! Why writing the arm as the constant is a *claim* and not decoration, in the shape 【P233a】
//! used the first time it renamed a dispatch key: the arm states one fact, "pc == this entry", and
//! the constant states the same fact about the same routine. So each row here is checked against
//! three machine readings that were written by other people's tools, not by us:
//! * the **listing label** the disassembler prints above the instruction at that address
//!   (`increase_score:` above `$5BB8`) must be the routine word written on the arm;
//! * the **routine-range table** must carry a row starting at that address whose routine cell is
//!   the same word — the table is what says the address opens a routine rather than a stage
//!   inside one;
//! * the arm must sit **inside `dispatch`** and bind the key to a `fn` the fused layer actually
//!   defines, so a key cannot be paired with a callee from a different family.
//!
//! ★Every address in this table has all three, which is why one table can hold them (fifteen when
//! 【P244a】 wrote this sentence; ★**twenty-four** as of 【P249a】, and the anti-idle witness below is
//! what prints that number rather than this comment): unlike 【P236a】's label-less return point or
//! 【P241a】's synthetic `L_4BE0:`, none of these words is ours.
//!
//! Not proven here: that a frame ever reaches any of these keys with that pc (the frame goldens and
//! the machine-diff replays pin which arms fire), nor anything about what the routine then draws.
//! ★These twelve arms are also the shape 【P237a】/【P242a】 kept hitting: a naming change that no
//! behavioural witness can see — the tooth in
//! `no_named_key_is_still_written_as_four_digits` exists because writing one arm back to
//! digits changes no byte of behaviour.

use crate::domain_bomb_dispatch_naming_tests::{doc_of, fused_layer, listing_text, registry};
use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    ADD_BOMB_SHRAPNEL_ENTRY, ADD_SHRAPNEL_ENTRY, BOMB_SHOT_FX_ENTRY, CHECK_BUTTON_ENTRY,
    CHECK_FALL_HIT_ENTRY, CHECK_SABOTAGE_ENTRY, DELAY_168_ENTRY, DELAY_41K_ENTRY,
    DO_DRAW_SCORE_ENTRY, DO_UPDATES_ENTRY, DRAW_BOMB_ENTRY, DRAW_GUN_BASE_ENTRY,
    DRAW_PARA_BODY_ENTRY, DRAW_PARA_NO_CHUTE_ENTRY, DRAW_SHRAP_FRAG_ENTRY, DRAW_WALKING_PARA_ENTRY,
    DROP_PARA_ENTRY, ERASE_AND_START_ENTRY, ERASE_DRAW_FLIER_ENTRY, EXPLODE_GUN_ENTRY,
    EXPLODE_PARA_ENTRY, FIRE_SHELL_ENTRY, INCREASE_SCORE_ENTRY, INIT_GAME_ENTRY, MAKE_SOUNDS_ENTRY,
    OUTPUT_CHAR_ENTRY, PRINT_DEC16_ENTRY, PRINT_STRING_ENTRY, PRINT_TITLE_ENTRY, READ_PADDLE_ENTRY,
    REDRAW_GUN_ENTRY, REDUCE_SCORE_ENTRY, SET_TEXT_PTR_ENTRY, TEST_BOMB_SHOT_ENTRY,
    TEST_FLIER_SHOT_ENTRY, TEST_PARA_SHOT_ENTRY, TEST_SHRP_HIT_FLIER_ENTRY,
    TEST_SHRP_HIT_PARA_ENTRY, TRY_CREATE_FLIER_ENTRY, TRY_DROP_PARA_ENTRY, UPDATE_FLIERS_ENTRY,
    UPDATE_PARAS_ENTRY, UPDATE_SHELLS_ENTRY, UPDATE_SHRAPNEL_ENTRY,
};

/// A dispatch key that has a name: our constant, the address it holds, the routine word the
/// listing uses, the routine-table row it starts, and the arm text the fused layer must read.
struct Key {
    name: &'static str,
    addr: u16,
    routine: &'static str,
    table_row: &'static str,
    arm: &'static str,
}

const KEYS: [Key; 44] = [
    Key {
        name: "REDRAW_GUN_ENTRY",
        addr: REDRAW_GUN_ENTRY,
        routine: "redraw_gun",
        table_row: "| `$4624` | `$469D` | gun | `redraw_gun` |",
        arm: "REDRAW_GUN_ENTRY => redraw_gun(c, bus),",
    },
    Key {
        name: "DELAY_168_ENTRY",
        addr: DELAY_168_ENTRY,
        routine: "delay_168",
        table_row: "| `$4BC3` | `$4BCB` | para | `delay_168` |",
        arm: "DELAY_168_ENTRY => delay_168(c, bus),",
    },
    Key {
        name: "DRAW_PARA_NO_CHUTE_ENTRY",
        addr: DRAW_PARA_NO_CHUTE_ENTRY,
        routine: "draw_para_no_chute",
        table_row: "| `$4BCB` | `$4C32` | para | `draw_para_no_chute` |",
        arm: "DRAW_PARA_NO_CHUTE_ENTRY => draw_para_no_chute(c, bus),",
    },
    Key {
        name: "DRAW_PARA_BODY_ENTRY",
        addr: DRAW_PARA_BODY_ENTRY,
        routine: "draw_para_body",
        table_row: "| `$4C32` | `$4CE6` | para | `draw_para_body` |",
        arm: "DRAW_PARA_BODY_ENTRY => draw_para_body(c, bus),",
    },
    Key {
        name: "EXPLODE_PARA_ENTRY",
        addr: EXPLODE_PARA_ENTRY,
        routine: "explode_para",
        table_row: "| `$4D36` | `$4D4A` | para | `explode_para` |",
        arm: "EXPLODE_PARA_ENTRY => explode_para(c, bus),",
    },
    Key {
        name: "ADD_SHRAPNEL_ENTRY",
        addr: ADD_SHRAPNEL_ENTRY,
        routine: "add_shrapnel",
        table_row: "| `$510E` | `$526C` | shrapnel | `add_shrapnel` |",
        arm: "ADD_SHRAPNEL_ENTRY => add_shrapnel(c, bus),",
    },
    Key {
        name: "INCREASE_SCORE_ENTRY",
        addr: INCREASE_SCORE_ENTRY,
        routine: "increase_score",
        table_row: "| `$5BB8` | `$5BE0` | score | `increase_score` |",
        arm: "INCREASE_SCORE_ENTRY => increase_score(c, bus),",
    },
    Key {
        name: "REDUCE_SCORE_ENTRY",
        addr: REDUCE_SCORE_ENTRY,
        routine: "reduce_score",
        table_row: "| `$5BE6` | `$5C12` | score | `reduce_score` |",
        arm: "REDUCE_SCORE_ENTRY => reduce_score(c, bus),",
    },
    Key {
        name: "DO_DRAW_SCORE_ENTRY",
        addr: DO_DRAW_SCORE_ENTRY,
        routine: "do_draw_score",
        table_row: "| `$5C12` | `$5C9D` | score | `do_draw_score` |",
        arm: "DO_DRAW_SCORE_ENTRY => do_draw_score(c, bus),",
    },
    Key {
        name: "EXPLODE_GUN_ENTRY",
        addr: EXPLODE_GUN_ENTRY,
        routine: "explode_gun",
        table_row: "| `$6C06` | `$6C31` | sound | `explode_gun` |",
        arm: "EXPLODE_GUN_ENTRY => explode_gun(c, bus),",
    },
    Key {
        name: "DRAW_GUN_BASE_ENTRY",
        addr: DRAW_GUN_BASE_ENTRY,
        routine: "draw_gun_base",
        table_row: "| `$6C31` | `$6C5B` | sound | `draw_gun_base` |",
        arm: "DRAW_GUN_BASE_ENTRY => draw_gun_base(c, bus),",
    },
    Key {
        name: "MAKE_SOUNDS_ENTRY",
        addr: MAKE_SOUNDS_ENTRY,
        routine: "make_sounds",
        table_row: "| `$6C5C` | `$6CD5` | sound | `make_sounds` |",
        arm: "MAKE_SOUNDS_ENTRY => make_sounds(c, bus),",
    }, // 【P244a】three keys that gained their name in the same batch as their call site: the
    // registry carried no constant for these entries before, so this is the shape 【P243a】's
    // note predicted — the next twelve are not free, they need a listing check first, and these
    // three passed it (label above the address, a range row starting there, section header).
    Key {
        name: "TEST_BOMB_SHOT_ENTRY",
        addr: TEST_BOMB_SHOT_ENTRY,
        routine: "test_bomb_shot",
        table_row: "| `$5FCF` | `$6018` | shells | `test_bomb_shot` |",
        arm: "TEST_BOMB_SHOT_ENTRY => test_bomb_shot(c, bus),",
    },
    Key {
        name: "TEST_PARA_SHOT_ENTRY",
        addr: TEST_PARA_SHOT_ENTRY,
        routine: "test_para_shot",
        table_row: "| `$6018` | `$60AD` | shells | `test_para_shot` |",
        arm: "TEST_PARA_SHOT_ENTRY => test_para_shot(c, bus),",
    },
    Key {
        name: "TEST_FLIER_SHOT_ENTRY",
        addr: TEST_FLIER_SHOT_ENTRY,
        routine: "test_flier_shot",
        table_row: "| `$688A` | `$6923` | flier | `test_flier_shot` |",
        arm: "TEST_FLIER_SHOT_ENTRY => test_flier_shot(c, bus),",
    },
    // ── 【P246a】 the shrapnel family: three arms whose callee the listing already names. ★Each
    // of these addresses was carrying a second bare site in the same batch (the landing byte of the
    // matching `JSR`), so naming an arm here is also what paid 【P244a】's other half.
    Key {
        name: "DRAW_SHRAP_FRAG_ENTRY",
        addr: DRAW_SHRAP_FRAG_ENTRY,
        routine: "draw_shrap_frag",
        table_row: "| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` |",
        arm: "DRAW_SHRAP_FRAG_ENTRY => draw_shrap_frag(c, bus),",
    },
    Key {
        name: "TEST_SHRP_HIT_PARA_ENTRY",
        addr: TEST_SHRP_HIT_PARA_ENTRY,
        routine: "test_shrp_hit_para",
        table_row: "| `$5491` | `$5552` | shrapnel | `test_shrp_hit_para` |",
        arm: "TEST_SHRP_HIT_PARA_ENTRY => test_shrp_hit_para(c, bus),",
    },
    Key {
        name: "TEST_SHRP_HIT_FLIER_ENTRY",
        addr: TEST_SHRP_HIT_FLIER_ENTRY,
        routine: "test_shrp_hit_flier",
        table_row: "| `$5552` | `$5646` | shrapnel | `test_shrp_hit_flier` |",
        arm: "TEST_SHRP_HIT_FLIER_ENTRY => test_shrp_hit_flier(c, bus),",
    }, // 【P247a】the two keys that were **also** the operand bytes of a hand-spelled `jsr_to`,
    // so each of these addresses was bare in two production places at once — and each arm is a
    // *key*, not a call, which is why the callee witness counts the calls separately.
    Key {
        name: "ERASE_DRAW_FLIER_ENTRY",
        addr: ERASE_DRAW_FLIER_ENTRY,
        routine: "erase_draw_flier",
        table_row: "| `$6368` | `$6418` | flier | `erase_draw_flier` |",
        arm: "ERASE_DRAW_FLIER_ENTRY => erase_draw_flier(c, bus),",
    },
    Key {
        name: "BOMB_SHOT_FX_ENTRY",
        addr: BOMB_SHOT_FX_ENTRY,
        routine: "bomb_shot_fx",
        table_row: "| `$6B1D` | `$6B2F` | bomb | `bomb_shot_fx` |",
        arm: "BOMB_SHOT_FX_ENTRY => bomb_shot_fx(c, bus),",
    }, // 【P249a】the four keys that were also the operand bytes of a hand-spelled call. ★The
    // widest shape found so far: each address was written bare in **two** places, so one name moves
    // this table's four-digit count and 【P238a】's split ruler in the same stroke — and ★these are
    // the first batch whose every address is a dispatch key, the mirror image of 【P248a】, whose
    // two entries were **neither** of them a pc the machine sits on.
    Key {
        name: "CHECK_BUTTON_ENTRY",
        addr: CHECK_BUTTON_ENTRY,
        routine: "check_button",
        table_row: "| `$423F` | `$4261` | input | `check_button` |",
        arm: "CHECK_BUTTON_ENTRY => check_button(c, bus),",
    },
    Key {
        name: "DRAW_BOMB_ENTRY",
        addr: DRAW_BOMB_ENTRY,
        routine: "draw_bomb",
        table_row: "| `$6A87` | `$6B1D` | bomb | `draw_bomb` |",
        arm: "DRAW_BOMB_ENTRY => draw_bomb(c, bus),",
    },
    Key {
        name: "DRAW_WALKING_PARA_ENTRY",
        addr: DRAW_WALKING_PARA_ENTRY,
        routine: "draw_walking_para",
        table_row: "| `$5A6B` | `$5B26` | sabotage | `draw_walking_para` |",
        arm: "DRAW_WALKING_PARA_ENTRY => draw_walking_para(c, bus),",
    },
    Key {
        name: "ADD_BOMB_SHRAPNEL_ENTRY",
        addr: ADD_BOMB_SHRAPNEL_ENTRY,
        routine: "add_bomb_shrapnel",
        table_row: "| `$6B2F` | `$6B49` | bomb | `add_bomb_shrapnel` |",
        arm: "ADD_BOMB_SHRAPNEL_ENTRY => add_bomb_shrapnel(c, bus),",
    },
    // 【P273a】the text family: five arms whose words the listing prints itself (`print_title:` above
    // `$6D8C` and its four friends). ★These five are also **callees** — `warm_init` calls
    // `print_title`, `print_string` runs 24 times inside `print_title` — so each row here is the
    // dispatch side of a call counted in
    // [`crate::domain_jsr_callee_naming_tests::CALLEES`]. The two tables read the same address from
    // two different machine facts (pc lands here / something `JSR`ed here), and both must hold.
    Key {
        name: "PRINT_TITLE_ENTRY",
        addr: PRINT_TITLE_ENTRY,
        routine: "print_title",
        table_row: "| `$6D8C` | `$7131` | text | `print_title` |",
        arm: "PRINT_TITLE_ENTRY => print_title(c, bus),",
    },
    Key {
        name: "PRINT_DEC16_ENTRY",
        addr: PRINT_DEC16_ENTRY,
        routine: "print_dec16",
        table_row: "| `$7131` | `$7166` | text | `print_dec16` |",
        arm: "PRINT_DEC16_ENTRY => print_dec16(c, bus),",
    },
    Key {
        name: "PRINT_STRING_ENTRY",
        addr: PRINT_STRING_ENTRY,
        routine: "print_string",
        table_row: "| `$7166` | `$718A` | text | `print_string` |",
        arm: "PRINT_STRING_ENTRY => print_string(c, bus),",
    },
    Key {
        name: "SET_TEXT_PTR_ENTRY",
        addr: SET_TEXT_PTR_ENTRY,
        routine: "set_text_ptr",
        table_row: "| `$718A` | `$719A` | text | `set_text_ptr` |",
        arm: "SET_TEXT_PTR_ENTRY => set_text_ptr(c, bus),",
    },
    Key {
        name: "OUTPUT_CHAR_ENTRY",
        addr: OUTPUT_CHAR_ENTRY,
        routine: "output_char",
        table_row: "| `$719A` | `$71A3` | text | `output_char` |",
        arm: "OUTPUT_CHAR_ENTRY => output_char(c, bus),",
    },
    // ── 【P279a】 the naming-debt close 【P273a】's queue ① booked: the last **fifteen** bare
    // arms, each one a routine whose word the listing prints itself (a label line above the
    // address, a range row starting at it). ★Twelve of them are **also** the split-byte callees
    // this batch converts, so each of those addresses travels as a name on both sides — the key
    // says "pc lands here", the callee table says "the ROM `JSR`s here"; three are dispatch-only
    // (`delay_41k`/`init_game` are called from `warm_init_key_loop`, which this crate does not
    // re-implement, and `erase_and_start` is reached by the boot `JMP` alone), and ★`self_destruct`
    // is the mirror image — a callee with no key at all, because nothing lands pc on it except
    // the `JSR` from `do_updates`.
    Key {
        name: "DELAY_41K_ENTRY",
        addr: DELAY_41K_ENTRY,
        routine: "delay_41k",
        table_row: "| `$4207` | `$4212` | input | `delay_41k` |",
        arm: "DELAY_41K_ENTRY => delay_41k(c, bus),",
    },
    Key {
        name: "READ_PADDLE_ENTRY",
        addr: READ_PADDLE_ENTRY,
        routine: "read_paddle",
        table_row: "| `$4212` | `$423F` | input | `read_paddle` |",
        arm: "READ_PADDLE_ENTRY => read_paddle(c, bus),",
    },
    Key {
        name: "DO_UPDATES_ENTRY",
        addr: DO_UPDATES_ENTRY,
        routine: "do_updates",
        table_row: "| `$427A` | `$42BB` | input | `do_updates` |",
        arm: "DO_UPDATES_ENTRY => do_updates(c, bus),",
    },
    Key {
        name: "ERASE_AND_START_ENTRY",
        addr: ERASE_AND_START_ENTRY,
        routine: "erase_and_start",
        table_row: "| `$42BC` | `$42D5` | init | `erase_and_start` |",
        arm: "ERASE_AND_START_ENTRY => erase_and_start(c, bus),",
    },
    Key {
        name: "TRY_DROP_PARA_ENTRY",
        addr: TRY_DROP_PARA_ENTRY,
        routine: "try_drop_para",
        table_row: "| `$441C` | `$454D` | para | `try_drop_para` |",
        arm: "TRY_DROP_PARA_ENTRY => try_drop_para(c, bus),",
    },
    Key {
        name: "DROP_PARA_ENTRY",
        addr: DROP_PARA_ENTRY,
        routine: "drop_para",
        table_row: "| `$454D` | `$4571` | para | `drop_para` |",
        arm: "DROP_PARA_ENTRY => drop_para(c, bus),",
    },
    Key {
        name: "UPDATE_PARAS_ENTRY",
        addr: UPDATE_PARAS_ENTRY,
        routine: "update_paras",
        table_row: "| `$4ABE` | `$4BC3` | para | `update_paras` |",
        arm: "UPDATE_PARAS_ENTRY => update_paras(c, bus),",
    },
    Key {
        name: "CHECK_FALL_HIT_ENTRY",
        addr: CHECK_FALL_HIT_ENTRY,
        routine: "check_fall_hit",
        table_row: "| `$4CE6` | `$4D36` | para | `check_fall_hit` |",
        arm: "CHECK_FALL_HIT_ENTRY => check_fall_hit(c, bus),",
    },
    Key {
        name: "UPDATE_SHRAPNEL_ENTRY",
        addr: UPDATE_SHRAPNEL_ENTRY,
        routine: "update_shrapnel",
        table_row: "| `$52EE` | `$5420` | shrapnel | `update_shrapnel` |",
        arm: "UPDATE_SHRAPNEL_ENTRY => update_shrapnel(c, bus),",
    },
    Key {
        name: "CHECK_SABOTAGE_ENTRY",
        addr: CHECK_SABOTAGE_ENTRY,
        routine: "check_sabotage",
        table_row: "| `$58F8` | `$5A6B` | sabotage | `check_sabotage` |",
        arm: "CHECK_SABOTAGE_ENTRY => check_sabotage(c, bus),",
    },
    Key {
        name: "INIT_GAME_ENTRY",
        addr: INIT_GAME_ENTRY,
        routine: "init_game",
        table_row: "| `$5CEC` | `$5DE9` | init | `init_game` |",
        arm: "INIT_GAME_ENTRY => init_game(c, bus),",
    },
    Key {
        name: "FIRE_SHELL_ENTRY",
        addr: FIRE_SHELL_ENTRY,
        routine: "fire_shell",
        table_row: "| `$5DEA` | `$5E83` | shells | `fire_shell` |",
        arm: "FIRE_SHELL_ENTRY => fire_shell(c, bus),",
    },
    Key {
        name: "UPDATE_SHELLS_ENTRY",
        addr: UPDATE_SHELLS_ENTRY,
        routine: "update_shells",
        table_row: "| `$5EAC` | `$5FCF` | shells | `update_shells` |",
        arm: "UPDATE_SHELLS_ENTRY => update_shells(c, bus),",
    },
    Key {
        name: "TRY_CREATE_FLIER_ENTRY",
        addr: TRY_CREATE_FLIER_ENTRY,
        routine: "try_create_flier",
        table_row: "| `$619A` | `$6277` | flier | `try_create_flier` |",
        arm: "TRY_CREATE_FLIER_ENTRY => try_create_flier(c, bus),",
    },
    Key {
        name: "UPDATE_FLIERS_ENTRY",
        addr: UPDATE_FLIERS_ENTRY,
        routine: "update_fliers",
        table_row: "| `$628A` | `$6368` | flier | `update_fliers` |",
        arm: "UPDATE_FLIERS_ENTRY => update_fliers(c, bus),",
    },
];

/// ★The arms still spelled as four hex digits. Pinned as a number, not assumed:
/// "twelve keys now have names" only means something while someone can still count the ones that
/// do not (【P236a】's anti-idle rule — a reader that silently stopped reading would pass).
/// ★【P279a】 the naming-debt close leaves this at **zero**: the last fifteen bare arms are named
/// above, so the dispatch table reads 44 named in this file + 6 named before 【P243a】 + 0 bare.
const KEYS_STILL_FOUR_DIGITS: usize = 0;
/// Every arm of the `match c.pc`, named or not. Together with the constant above this says the
/// reader walked the whole table: 50 arms, 29 of them four digits, 15 in [`KEYS`], and the six
/// below named by the batches before 【P243a】. ★【P249a】 moved four more (50 arms, ★**20** four
/// digits, ★**24** here, 6 there) — ★the largest single move of this table since 【P243a】 opened it,
/// and the first batch where a key was also a hand-spelled callee, so each of these four arms took a
/// second site with it. ★【P246a】 moved three more of the four-digit side into
/// [`KEYS`] (50 arms, 26 four digits, 18 here, 6 there). ★【P247a】 moved two more (50 arms, ★**24**
/// four digits, ★**20** here, 6 there). ★【P273a】 moved five more, and every one of them is also a
/// callee (50 arms, ★**15** four digits, ★**29** here, 6 there) — the arm count itself has not moved
/// since 【P243a】 filled the last of them, so 15 + 29 + 6 is the whole table read three ways.
/// ★【P279a】 moved the last fifteen (50 arms, ★**0** four digits, ★**44** here, 6 there) — the
/// table's bare side is empty, and 44 + 0 + 6 is the whole table read three ways for the first time.
const DISPATCH_ARMS: usize = 50;

/// The arms 【P233a】/【P235a】/【P236a】 had already renamed. ★Written out rather than counted
/// away: "18 named arms" would also be true if one of these six quietly went back to digits while
/// some other arm gained an unrelated name, and that is exactly the drift worth catching.
const KEYS_NAMED_BEFORE_THIS_BATCH: [&str; 6] = [
    "COLD_INIT_ENTRY",
    "WARM_INIT_ENTRY",
    "MAIN_LOOP_ENTRY",
    "TRY_DROP_BOMB_ENTRY",
    "UPDATE_BOMBS_ENTRY",
    "LATE_ENTRY",
];

/// Is a callee name made only of lowercase words and digits, like every routine in this file?
fn plain_word(ch: char) -> bool {
    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'
}

/// Is `hex` (lowercase, no prefix) written as an arm key anywhere in `text`?
fn four_digit_arm(text: &str, addr: u16) -> bool {
    let lower = format!("0x{addr:04x} =>");
    let upper = format!("0x{addr:04X} =>");
    text.contains(&lower) || text.contains(&upper)
}

/// The body of `pub fn dispatch`, so an arm is only ever counted where a dispatch key can be one.
fn dispatch_body(text: &str) -> String {
    let start = text
        .find("pub fn dispatch")
        .expect("the fused layer has a dispatch function");
    let end = text[start..]
        .find("\n}\n")
        .map(|off| start + off)
        .expect("the dispatch function closes");
    text[start..end].to_string()
}

/// The arms, in source order: any line of the form `KEY => routine(c, bus),`.
fn arms(body: &str) -> Vec<String> {
    body.lines()
        .map(str::trim)
        .filter(|line| {
            let Some((key, call)) = line.split_once(" => ") else {
                return false;
            };
            let key_is_a_site = key.starts_with("0x")
                || key
                    .chars()
                    .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_');
            let call_is_a_routine = call
                .strip_suffix("(c, bus),")
                .is_some_and(|callee| !callee.is_empty() && callee.chars().all(plain_word));
            key_is_a_site && call_is_a_routine
        })
        .map(str::to_string)
        .collect()
}

/// The two addresses a routine-table range row prints, in order.
fn row_start(row: &str) -> u16 {
    let cell = row
        .split('|')
        .nth(1)
        .unwrap_or_else(|| panic!("not a table row: {row}"))
        .trim()
        .trim_matches('`');
    let hex = cell
        .strip_prefix('$')
        .unwrap_or_else(|| panic!("the row's first cell is not an address: {row}"));
    u16::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("unreadable address in {row}"))
}

/// ★The strong one, and the reason a wrong digit in `ram_map` cannot survive this batch: for each
/// of the twelve, the label the disassembler prints **at our constant's address** must be the same
/// word the arm names as the callee.
#[test]
fn each_named_dispatch_key_is_the_label_the_listing_prints_at_that_address() {
    let book = listing();
    for key in KEYS {
        let labels = book.labels.get(&key.addr).unwrap_or_else(|| {
            panic!(
                "{}: the listing prints no label above ${:04X}, so the arm may not claim `{}`",
                key.name, key.addr, key.routine
            )
        });
        assert!(
            labels.iter().any(|label| label == key.routine),
            "{}: the labels above ${:04X} are {labels:?}, none of which is the arm's `{}`",
            key.name,
            key.addr,
            key.routine
        );
    }
}

/// The arm, the table row, and the definition have to agree on one routine. A key renamed to
/// another family's constant, or an arm rebound to another callee, breaks one of the three legs.
#[test]
fn the_arm_binds_the_key_to_the_routine_the_table_row_names() {
    let text = fused_layer();
    let body = dispatch_body(&text);
    let listed = listing_text();
    for key in KEYS {
        assert!(
            listed.contains(key.table_row),
            "{}: the routine table no longer prints `{}`",
            key.name,
            key.table_row
        );
        assert_eq!(
            row_start(key.table_row),
            key.addr,
            "{}: the row starts somewhere else, so this address opens no routine",
            key.name
        );
        assert_eq!(
            body.matches(key.arm).count(),
            1,
            "{}: the dispatch table should read exactly `{}`",
            key.name,
            key.arm
        );
        let opens = format!("\nfn {}<", key.routine);
        assert!(
            text.contains(&opens),
            "{}: the fused layer never defines `{}`, so the arm calls something it does not have",
            key.name,
            key.routine
        );
    }
}

/// ★The anti-idle guard for this file: the twelve arms are only twelve because the reader counted
/// the rest. Both numbers are exact, so a table that grows, shrinks, or stops being read moves one
/// of them and this witness says so.
#[test]
fn the_keys_left_as_four_digits_are_counted_so_this_witness_cannot_go_vacuous() {
    let body = dispatch_body(&fused_layer());
    let arms = arms(&body);
    assert_eq!(
        arms.len(),
        DISPATCH_ARMS,
        "the dispatch table no longer has {DISPATCH_ARMS} arms: counted {}",
        arms.len()
    );
    let four_digits: Vec<&String> = arms.iter().filter(|arm| arm.starts_with("0x")).collect();
    assert_eq!(
        four_digits.len(),
        KEYS_STILL_FOUR_DIGITS,
        "★{} keys are still four digits, not {KEYS_STILL_FOUR_DIGITS}: {four_digits:?}",
        four_digits.len()
    );
    let named: Vec<&str> = arms
        .iter()
        .filter(|arm| !arm.starts_with("0x"))
        .map(|arm| arm.split_once(" => ").expect("an arm splits").0)
        .collect();
    let mut expected: Vec<&str> = KEYS.iter().map(|key| key.name).collect();
    expected.extend_from_slice(&KEYS_NAMED_BEFORE_THIS_BATCH);
    let mut named_sorted = named.clone();
    named_sorted.sort_unstable();
    expected.sort_unstable();
    let named_here = KEYS.len();
    let named_before = KEYS_NAMED_BEFORE_THIS_BATCH.len();
    assert_eq!(
        named_sorted, expected,
        "the set of named dispatch arms is no longer the {named_here} in this table plus the \
         {named_before} named by the batches before 【P243a】"
    );
}

/// ★The tooth against the exact regression this batch makes cheap: an arm written back to digits
/// behaves identically, so only a naming witness can see it. The digits must be **gone** from the
/// file, not merely absent from one arm.
#[test]
fn no_named_key_is_still_written_as_four_digits() {
    let text = fused_layer();
    for key in KEYS {
        assert!(
            !four_digit_arm(&text, key.addr),
            "{}: ${:04X} is still spelled as a four-digit arm key somewhere, so the table now \
             says the same thing twice under two spellings",
            key.name,
            key.addr
        );
    }
}

/// The prose above each constant still says which routine it opens. ★Held separately from the
/// behaviour witnesses on purpose: 【P241a】's lesson was that a doc edit and a digit edit need
/// different teeth, because only one of them moves the machine.
#[test]
fn the_doc_above_each_key_says_which_routine_it_opens() {
    let reg = registry();
    for key in KEYS {
        let doc = doc_of(&reg, key.name);
        let upper = format!("${:04X}", key.addr);
        let lower = format!("${:04x}", key.addr);
        assert!(
            doc.contains(&upper) || doc.contains(&lower),
            "{}: its doc no longer cites the address {}",
            key.name,
            upper
        );
        assert!(
            doc.contains(key.routine),
            "{}: its doc no longer names the routine `{}` the arm calls",
            key.name,
            key.routine
        );
    }
}
