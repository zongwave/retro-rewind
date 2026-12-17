//! Read-only projection of the compatibility machine into `sabotage-domain`.
//!
//! Every address here is part of the verified layout documented in
//! `implementations/js/games/sabotage_js/docs/LAYOUT.md`. This module only
//! reads RAM; it never writes, steps, or changes bus timing.

use apple2_machine::bus::Apple2Bus;
use sabotage_domain::{
    Bcd16, Bomb, DomainSnapshot, Fixed8x8, Flier, Para, SaboteurWalk, Shell, Shrapnel,
};

const CUR_SCORE: usize = crate::ram_map::SCORE_LO as usize;
const HIGH_SCORE: usize = crate::ram_map::HIGH_SCORE_LO as usize;

const ACTIVE_BOMBER_COUNT: usize = crate::ram_map::ACTIVE_BOMBER_COUNT as usize;
const DROP_EVENT_COUNTER: usize = crate::ram_map::DROP_EVENT_COUNTER as usize;
const FLIER_CREATE_COUNTER: usize = crate::ram_map::FLIER_CREATE_COUNTER as usize;
const BUTTON_FIRE_COUNTER: usize = crate::ram_map::BUTTON_FIRE_COUNTER as usize;
const DELAY_COUNTER: usize = crate::ram_map::DELAY_COUNTER as usize;
const BOMBER_MODE: usize = crate::ram_map::BOMBER_MODE as usize;
const BOMB_DROP_COUNTER: usize = crate::ram_map::BOMB_DROP_COUNTER as usize;
const SABOTAGE_SIDE: usize = crate::ram_map::SABOTAGE_SIDE as usize;
/// The `$5B26-$5B2D` saboteur walk block (minus `$5B28`).
const PARA_HORIZ_MVMT: usize = crate::ram_map::PARA_HORIZ_MVMT as usize;
const WALK_IN_PROGRESS: usize = crate::ram_map::WALK_IN_PROGRESS as usize;
const PARWALK_X_HI: usize = crate::ram_map::PARWALK_X_HI as usize;
const PARWALK_X_LO: usize = crate::ram_map::PARWALK_X_LO as usize;
const PARWALK_Y: usize = crate::ram_map::PARWALK_Y as usize;
const SABO_ANIM_MODE: usize = crate::ram_map::SABO_ANIM_MODE as usize;
const PARA_EXTRA_DROP: usize = crate::ram_map::PARA_EXTRA_DROP as usize;
/// `$6429`: helicopter count — `$58F8` defers the saboteur walk while it is
/// nonzero, so it belongs to the domain contract (see `FlierFrame`).
const HELICOPTER_COUNT: usize = crate::ram_map::HELI_COUNT as usize;
/// `$6CD7`: the sound mute gate — the live bomb count `$69D6` republishes
/// every frame. Nonzero mutes every effect but effect `6` in the player `$6C5C`.
const ACTIVE_BOMB_COUNT: usize = crate::ram_map::ACTIVE_BOMB_COUNT as usize;
/// `$6CD5:$6CD6`: the sound pair — effect/voice byte and step byte. See
/// [`sabotage_domain::advance_sound`] for the player's three exits.
const SOUND_EFFECT: usize = crate::ram_map::SOUND_EFFECT as usize;
const SOUND_STEP: usize = crate::ram_map::SOUND_STEP as usize;
const DIFFICULTY: usize = crate::ram_map::DIFFICULTY as usize;
const DESIRED_GUN_ANGLE: usize = crate::ram_map::DESIRED_GUN_ANGLE as usize;
/// `$42DC`/`$42DD`: the last paddle reading per paddle, indexed by
/// `$42DE` (the machine's `SBC $42DC,X`).
const PADDLE_PREV: usize = crate::ram_map::PADDLE_PREV_BASE as usize;
const PADDLE_NUM: usize = crate::ram_map::PADDLE_NUM as usize;
const PADDLE_SEL_FLAG: usize = crate::ram_map::PADDLE_SEL_FLAG as usize;
const HELI_MODE_COUNTER: usize = crate::ram_map::HELI_MODE_COUNTER as usize;
const RNG_STATE: usize = crate::ram_map::RNG_WORD_LO as usize;
const EXPLODING_GUN_COUNTER: usize = crate::ram_map::GUN_DESTROY_TIMER as usize;
const OLD_GUN_ANGLE: usize = crate::ram_map::OLD_GUN_ANGLE as usize;
const CURRENT_GUN_ANGLE: usize = crate::ram_map::CURRENT_GUN_ANGLE as usize;
/// `$60AD`: shell guidance mode (stored launch vector vs live gun angle).
const IS_STEERABLE: usize = 0x60ad;
const PARA_DROP_THRESHOLD: usize = crate::ram_map::PARA_DROP_THRESHOLD as usize;
const FLIER_CREATE_THRESHOLD: usize = crate::ram_map::FLIER_CREATE_THRESHOLD as usize;
const WAVE_COUNTER: usize = crate::ram_map::WAVE_COUNTER as usize;

const SHELL_BASE: usize = 0x42f5;
/// `$4340`: scan slot 7's twin byte — outside the eight nine-byte records, so it
/// exports as its own field rather than as part of a shell (see P111a).
const SHELL_WINDOW_TAIL: usize = 0x4340;
const SHELL_STRIDE: usize = 9;
const FLIER_BASE: usize = crate::ram_map::FLIER_BASE as usize;
pub(crate) const FLIER_STRIDE: usize = 10;
const PARA_BASE: usize = crate::ram_map::PARA_BASE as usize;
pub(crate) const PARA_STRIDE: usize = 5;
const GROUND_BASE: usize = crate::ram_map::GROUND_BASE as usize;
// 【P206a】The bomb record's layout lives in [`crate::ram_map`] and is read from there, so the
// projection and the routine layer cannot disagree about which offset is `old_y`: this file used
// to spell seven of these nine addresses a second time.
const BOMB_OLD_STATUS: usize = crate::ram_map::BOMB_OLD_STATUS as usize;
const BOMB_OLD_X_LO: usize = crate::ram_map::BOMB_OLD_X_LO as usize;
const BOMB_OLD_X_HI: usize = crate::ram_map::BOMB_OLD_X_HI as usize;
const BOMB_OLD_Y: usize = crate::ram_map::BOMB_OLD_Y as usize;
const BOMB_STATUS: usize = crate::ram_map::BOMB_STATUS as usize;
const BOMB_X_LO: usize = crate::ram_map::BOMB_X_LO as usize;
const BOMB_X_HI: usize = crate::ram_map::BOMB_X_HI as usize;
const BOMB_Y: usize = crate::ram_map::BOMB_Y as usize;
const BOMB_VELOCITY_INDEX: usize = crate::ram_map::BOMB_VELOCITY_INDEX as usize;

/// `$42E8` — the gun-destroy timer: 【P151a】's 99-frame countdown, loaded `$FF` by whatever
/// retired the bomb and counted down by the frame's late entry until it hits zero and the
/// machine goes round `warm_init`.
#[cfg(test)]
const GUN_DESTROY_TIMER: usize = crate::ram_map::GUN_DESTROY_TIMER as usize;

/// 【P156a】The byte ranges a store-tracing witness may watch to ask **"who wrote this
/// record"**.
///
/// The whole projection below is `#[cfg(test)]`: it exists so a witness can ask the module that
/// owns the layout which record a traced store landed on, and nothing in the shipped frame loop
/// reads record bytes out of RAM any more. The gate keeps that honest — an instrument that only
/// tests use should not be shipped as if it were part of the domain — and the day a runtime
/// caller wants it, lifting the gate is the change.
///
/// The addresses stay here, in the projection that owns them (module doc): a witness that
/// traces stores asks *this module* which record an address belongs to rather than keeping a
/// second copy of the layout. A second copy would be a second thing to get wrong, and the
/// whole point of P156a is that an attribution has exactly one source.
#[cfg(test)]
pub(crate) const SHELL_RANGE: std::ops::Range<usize> = SHELL_BASE..FLIER_BASE;
/// The nine one-byte-per-slot bomb arrays, from `$6B49` (`old_status`) through the last
/// `velocity_index` slot — one contiguous block, so a watch covers a record by covering it.
#[cfg(test)]
pub(crate) const BOMB_RANGE: std::ops::Range<usize> =
    BOMB_OLD_STATUS..BOMB_VELOCITY_INDEX + sabotage_domain::BOMB_SLOTS;

/// The gun-destroy timer as a one-byte range, so a traced frame can be asked **"who armed the
/// death countdown"** in the same log as "who retired the record" — the two events are the same
/// store's consequences, and a log that names one by record and the other by address invites a
/// reader to think they are unrelated.
#[cfg(test)]
pub(crate) const GUN_TIMER_RANGE: std::ops::Range<usize> = GUN_DESTROY_TIMER..GUN_DESTROY_TIMER + 1;

/// `$007F` — the byte a sprite pass reads as **"may a page contact do anything at all"**. It is
/// not a flag with one owner: the shell pass leaves the shell's own row in it, the bomb pass
/// clears it for the erase leg (`$69DB STX $7F`) and arms it for the draw leg (`$6A01 INC $7F`),
/// and the draw pass' collision helper bails out without raising the latch and without running
/// the shell scan while it reads zero (`$6AD4 LDA $7F` / `$6AD6 BEQ DrawBomb_Return`).
#[cfg(test)]
const PAGE_CONTACT_GATE: usize = 0x007f;

/// `$0081` — the contact latch: `$6AD8 LDA #$01` / `$6ADA STA $81` raises it the moment a sprite
/// being *drawn* comes back out of the page unequal to itself, i.e. the frame found real ink
/// under the sprite. Raising it is what lets the shell scan run. The byte has other owners — the
/// para-shot helper stores a column into it at `$601D`, and the score/garbage digits move it
/// hundreds of times a frame from `$540E`/`$543C`/`$546B` — which is exactly why 【P159a】 names
/// the `pc` that raised it instead of treating the byte as a flag it owns.
#[cfg(test)]
const CONTACT_LATCH: usize = 0x0081;

/// The pass gate as a one-byte range, so a traced frame can answer "was the draw pass armed" in
/// the same log that answers "who retired the record".
#[cfg(test)]
pub(crate) const CONTACT_GATE_RANGE: std::ops::Range<usize> =
    PAGE_CONTACT_GATE..PAGE_CONTACT_GATE + 1;

/// The latch as a one-byte range, for the same reason: 【P159a】 asks whether the draw pass'
/// kill branch was ever reached in a real frame, and the branch always raises the latch first.
#[cfg(test)]
pub(crate) const CONTACT_LATCH_RANGE: std::ops::Range<usize> = CONTACT_LATCH..CONTACT_LATCH + 1;

/// Which record field a byte inside the watched ranges belongs to: a shell record, a bomb
/// array, the gun-destroy timer, or one of the two zero-page collision bytes 【P159a】 added.
///
/// Structured rather than pre-formatted, because 【P156a】's witness has to *assert* on the
/// record — "the write to `status` on bomb slot 1" — and a witness that parsed its own log
/// line back apart would be reading a string instead of the projection. [`Display`] renders the
/// name the log prints, so the name still has exactly one definition.
#[cfg(test)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct RecordField {
    /// Which block of records the byte sits in: `shell` or `bomb`.
    pub record: &'static str,
    /// Which record inside that block.
    pub slot: usize,
    /// Which field inside that record: `active`, `status`, `y_hi`, …
    pub field: &'static str,
}

#[cfg(test)]
impl core::fmt::Display for RecordField {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(out, "{}[{}].{}", self.record, self.slot, self.field)
    }
}

/// The shell record covering `addr`: nine bytes per record — active, then `x`/`y`/`dx`/`dy` as
/// fixed-point pairs.
///
/// [`SHELL_RANGE`] runs to [`FLIER_BASE`], which is past the last shell record: the scan-slot
/// twin bytes at [`SHELL_WINDOW_TAIL`] sit in the same interval and belong to no shell. Naming
/// them `shell[8].…` would attribute a store to a record that does not exist, so anything past
/// [`sabotage_domain::SHELL_SLOTS`] records answers `None` and the witness reports it as a bare
/// address instead.
#[cfg(test)]
fn shell_field(addr: usize) -> Option<RecordField> {
    let offset = addr - SHELL_BASE;
    let slot = offset / SHELL_STRIDE;
    let names = [
        "active", "x_lo", "x_hi", "y_lo", "y_hi", "dx_lo", "dx_hi", "dy_lo", "dy_hi",
    ];
    let field = *names.get(offset % SHELL_STRIDE)?;
    (slot < sabotage_domain::SHELL_SLOTS).then_some(RecordField {
        record: "shell",
        slot,
        field,
    })
}

/// The bomb array covering `addr` (one byte per slot, nine arrays).
#[cfg(test)]
fn bomb_field(addr: usize) -> Option<RecordField> {
    let arrays: [(&str, usize); 9] = [
        ("old_status", BOMB_OLD_STATUS),
        ("old_x_lo", BOMB_OLD_X_LO),
        ("old_x_hi", BOMB_OLD_X_HI),
        ("old_y", BOMB_OLD_Y),
        ("status", BOMB_STATUS),
        ("x_lo", BOMB_X_LO),
        ("x_hi", BOMB_X_HI),
        ("y", BOMB_Y),
        ("velocity_index", BOMB_VELOCITY_INDEX),
    ];
    for (field, base) in arrays {
        if addr >= base && addr < base + sabotage_domain::BOMB_SLOTS {
            return Some(RecordField {
                record: "bomb",
                slot: addr - base,
                field,
            });
        }
    }
    None
}

/// The record a traced store landed on — `bomb[1].status`, `shell[4].active` — or `None`
/// outside the two watched ranges. Written for 【P156a】's store log: the point is that a log
/// line says *which record field* a `pc` wrote rather than quoting a bare address, and the
/// addresses behind that answer live only here (module doc).
#[cfg(test)]
pub(crate) fn record_field(addr: usize) -> Option<RecordField> {
    if SHELL_RANGE.contains(&addr) {
        shell_field(addr)
    } else if BOMB_RANGE.contains(&addr) {
        bomb_field(addr)
    } else if GUN_TIMER_RANGE.contains(&addr) {
        Some(RecordField {
            record: "gun",
            slot: 0,
            field: "destroy_timer",
        })
    } else if CONTACT_GATE_RANGE.contains(&addr) {
        Some(RecordField {
            record: "page",
            slot: 0,
            field: "contact_gate",
        })
    } else if CONTACT_LATCH_RANGE.contains(&addr) {
        Some(RecordField {
            record: "page",
            slot: 0,
            field: "contact_latch",
        })
    } else {
        None
    }
}

const SHRP_X_PIXEL_X8: usize = 0x5850;
const SHRP_X_COLUMN: usize = 0x585e;
const SHRP_X_VELOCITY: usize = 0x586c;
const SHRP_Y: usize = 0x587a;
const SHRP_Y_VELOCITY: usize = 0x5888;
const SHRP_STATUS: usize = 0x5896;
const SHRP_COLOR: usize = 0x58a4;
const SHRP_OLD_X_PIXEL_X8: usize = 0x58b2;
const SHRP_OLD_X_COLUMN: usize = 0x58c0;
const SHRP_OLD_Y: usize = 0x58ce;
const SHRP_OLD_STATUS: usize = 0x58dc;
const SHRP_OLD_COLOR: usize = 0x58ea;
/// `$52E5`: shrapnel slot-scan cursor (the next `add_shrapnel` start).
const SHRP_CURSOR: usize = crate::ram_map::SHRAPNEL_SPAWN_SCAN_CURSOR as usize;

/// `$6C5B`: `explode_gun`'s gun-pedestal once flag (a spare byte living in code space).
const GUN_BASE_ONCE_FLAG: usize = crate::ram_map::GUN_BASE_ONCE_FLAG as usize;

pub fn snapshot(bus: &Apple2Bus) -> DomainSnapshot {
    let ram: &[u8] = &bus.ram[..];
    DomainSnapshot {
        score: Bcd16::new(ram[CUR_SCORE], ram[CUR_SCORE + 1]),
        high_score: Bcd16::new(ram[HIGH_SCORE], ram[HIGH_SCORE + 1]),
        // ★【P214a】No RAM byte feeds this one: [`crate::machine_awaits_key`]
        // reads it off the program counter, and `SemanticMachine::domain_snapshot`
        // fills it in. Left false here because this export deliberately sees RAM only.
        awaits_key: false,
        // ★【P268a】【P90a】那句「40 列页面不在这份导出映射的 RAM 状态里」**错在後半句**：
        // `$6D8C` 印出去的那 960 个显示格本身就住在 RAM，所以这一枚**有**纯 RAM
        // 读数—— [`crate::text_readout::printout_from_cells`] 现读现得，标签不在位 /
        // 字段里有非数字 / 带前导零才交 `None`（那句话的意思是「这一页不是 `$6D8C`
        // 作的」，不是「读不出这一枚」）。★从此这枚不再是「机器从不反驳」的那一枚：
        // `diff_fields` 的单边形状（机器 `Some` 才钉住领域的声明）现在每帧都说得上话。
        printout: crate::text_readout::printout_from_ram(ram),

        difficulty: ram[DIFFICULTY],
        desired_gun_angle: ram[DESIRED_GUN_ANGLE],
        paddle_prev: [ram[PADDLE_PREV], ram[PADDLE_PREV + 1]],
        paddle_num: ram[PADDLE_NUM],
        paddle_sel_flag: ram[PADDLE_SEL_FLAG],
        current_gun_angle: ram[CURRENT_GUN_ANGLE],
        old_gun_angle: ram[OLD_GUN_ANGLE],
        exploding_gun_counter: ram[EXPLODING_GUN_COUNTER],
        is_steerable: ram[IS_STEERABLE],

        active_bomber_count: ram[ACTIVE_BOMBER_COUNT],
        active_bomb_count: ram[ACTIVE_BOMB_COUNT],
        sound_pair: [ram[SOUND_EFFECT], ram[SOUND_STEP]],
        drop_event_counter: ram[DROP_EVENT_COUNTER],
        flier_create_counter: ram[FLIER_CREATE_COUNTER],
        button_fire_counter: ram[BUTTON_FIRE_COUNTER],
        delay_counter: ram[DELAY_COUNTER],
        bomber_mode: ram[BOMBER_MODE],
        bomb_drop_counter: ram[BOMB_DROP_COUNTER],
        sabotage_side: ram[SABOTAGE_SIDE],
        saboteur: SaboteurWalk {
            horizontal_mvmt: ram[PARA_HORIZ_MVMT],
            walk_in_progress: ram[WALK_IN_PROGRESS],
            walk_x_hi: ram[PARWALK_X_HI],
            walk_x_lo: ram[PARWALK_X_LO],
            walk_y: ram[PARWALK_Y],
            anim_mode: ram[SABO_ANIM_MODE],
            extra_drop: ram[PARA_EXTRA_DROP],
        },
        helicopter_count: ram[HELICOPTER_COUNT],
        heli_mode_counter: word(ram, HELI_MODE_COUNTER),
        rng_state: word(ram, RNG_STATE),
        para_drop_threshold: ram[PARA_DROP_THRESHOLD],
        flier_create_threshold: ram[FLIER_CREATE_THRESHOLD],
        wave_counter: ram[WAVE_COUNTER],

        ground: std::array::from_fn(|column| ram[GROUND_BASE + column]),
        shells: std::array::from_fn(|slot| shell(ram, SHELL_BASE + slot * SHELL_STRIDE)),
        shell_window_tail: ram[SHELL_WINDOW_TAIL],
        fliers: std::array::from_fn(|slot| flier(ram, FLIER_BASE + slot * FLIER_STRIDE)),
        paras: std::array::from_fn(|slot| para(ram, PARA_BASE + slot * PARA_STRIDE)),
        bombs: std::array::from_fn(|slot| bomb(ram, slot)),
        shrapnel: std::array::from_fn(|slot| shrapnel(ram, slot)),
        shrapnel_cursor: ram[SHRP_CURSOR],
        gun_base_drawn: ram[GUN_BASE_ONCE_FLAG] != 0,
    }
}

fn word(ram: &[u8], addr: usize) -> u16 {
    u16::from(ram[addr]) | (u16::from(ram[addr + 1]) << 8)
}

fn shell(ram: &[u8], base: usize) -> Shell {
    Shell {
        active: ram[base],
        x: Fixed8x8::new(ram[base + 1], ram[base + 2]),
        y: Fixed8x8::new(ram[base + 3], ram[base + 4]),
        dx: Fixed8x8::new(ram[base + 5], ram[base + 6]),
        dy: Fixed8x8::new(ram[base + 7], ram[base + 8]),
    }
}

fn flier(ram: &[u8], base: usize) -> Flier {
    Flier {
        old_status: ram[base],
        old_y: ram[base + 1],
        old_x_column: ram[base + 2],
        old_x_pixel: ram[base + 3],
        status: ram[base + 4],
        y: ram[base + 5],
        x_column: ram[base + 6],
        x_pixel: ram[base + 7],
        x_velocity: ram[base + 8],
        y_velocity: ram[base + 9],
    }
}

fn para(ram: &[u8], base: usize) -> Para {
    Para {
        status: ram[base],
        old_status: ram[base + 1],
        x: ram[base + 2],
        y: ram[base + 3],
        old_y: ram[base + 4],
    }
}

fn bomb(ram: &[u8], slot: usize) -> Bomb {
    Bomb {
        old_status: ram[BOMB_OLD_STATUS + slot],
        old_x_lo: ram[BOMB_OLD_X_LO + slot],
        old_x_hi: ram[BOMB_OLD_X_HI + slot],
        old_y: ram[BOMB_OLD_Y + slot],
        status: ram[BOMB_STATUS + slot],
        x_lo: ram[BOMB_X_LO + slot],
        x_hi: ram[BOMB_X_HI + slot],
        y: ram[BOMB_Y + slot],
        velocity_index: ram[BOMB_VELOCITY_INDEX + slot],
    }
}

fn shrapnel(ram: &[u8], slot: usize) -> Shrapnel {
    Shrapnel {
        x_pixel_x8: ram[SHRP_X_PIXEL_X8 + slot],
        x_column: ram[SHRP_X_COLUMN + slot],
        x_velocity: ram[SHRP_X_VELOCITY + slot],
        y: ram[SHRP_Y + slot],
        y_velocity: ram[SHRP_Y_VELOCITY + slot],
        status: ram[SHRP_STATUS + slot],
        color: ram[SHRP_COLOR + slot],
        old_x_pixel_x8: ram[SHRP_OLD_X_PIXEL_X8 + slot],
        old_x_column: ram[SHRP_OLD_X_COLUMN + slot],
        old_y: ram[SHRP_OLD_Y + slot],
        old_status: ram[SHRP_OLD_STATUS + slot],
        old_color: ram[SHRP_OLD_COLOR + slot],
    }
}

/// 【P160a】the layout the **draw pass' own shell scan** reads (`$6AE2-$6B0F`, inside
/// `DrawBomb_CheckComm`).
///
/// The scan is a second view over the *same* bytes as [`SHELL_RANGE`], taken five bytes at a time
/// instead of nine: `$6AE2 LDY $42F5,X` asks whether the slot is live, `$6AE7`/`$6AEE` read its
/// `y_hi`/`x_hi`, and `$6B01` pays for a credited slot out of a twin array that starts one window
/// past the eight slots. Naming the offsets here keeps a witness from re-deriving the stride —
/// and the stride mismatch with the nine-byte records is not a typo to fix but the machine's own
/// quirk, which `sabotage_domain`'s `BombScanWindow::from_shell_records` reproduces.
#[cfg(test)]
pub(crate) const SHELL_SCAN_STRIDE: usize = 5;
/// `$42F5` — slot 0's live byte; `+1` is `x_hi`, `+3` is `y_hi` (stride [`SHELL_SCAN_STRIDE`]).
#[cfg(test)]
pub(crate) const SHELL_SCAN_BASE: usize = SHELL_BASE;
/// `$431D` — slot 0's twin byte, which `$6B01 STA $431D,X` zeroes when the scan credits a shell.
#[cfg(test)]
pub(crate) const SHELL_SCAN_TWIN_BASE: usize = 0x431d;
/// `$4EDE` — column-to-byte-index table; the scan takes the shell's at `$6AF1`.
#[cfg(test)]
pub(crate) const XC_TO_BYTE_TABLE: usize = 0x4ede;
/// `$4FF6` — column-to-pixel-mask table; the scan takes the shell's at `$6AF8`.
#[cfg(test)]
pub(crate) const XC_TO_PIXEL_TABLE: usize = crate::ram_map::XC_TO_PIXEL_TABLE as usize;
/// `$0077` — the row the sprite pass is standing on when it found the contact.
#[cfg(test)]
pub(crate) const SCAN_ROW_ZP: usize = 0x0077;
/// `$007B` — the byte index the sprite pass saved at `$6ADE`, which the shell's column is compared
/// with at `$6AF4`.
#[cfg(test)]
pub(crate) const SCAN_BYTE_ZP: usize = 0x007b;
/// `$007C` — the sprite byte that collided (saved at `$6AD2`); the shell's pixel mask is ANDed
/// with it at `$6AFB`.
#[cfg(test)]
pub(crate) const SCAN_MASK_ZP: usize = 0x007c;
