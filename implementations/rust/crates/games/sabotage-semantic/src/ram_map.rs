//! The machine-address registry for `sabotage-semantic`'s production layers.
//!
//! The standard (user standing order, 2026-12-15) is that a 16-bit address in Rust
//! code gets a name whose documentation says where it comes from, instead of being
//! retyped at each use. [`crate::hex_ledger_tests`] enforces that on this crate's
//! production files; this module is where the names live.
//!
//! # Why a registry rather than a constant per module
//!
//! The fused routine layer ([`crate::semantic_routines`]) and the RAM projection
//! ([`crate::domain_export`]) walk the **same** layout: the routine layer executes the
//! ROM's own `LDA $42E4`, the projection reads `$42E4` into
//! [`sabotage_domain::DomainSnapshot::rng_state`]. Two modules spelling the same
//! address separately are two things to get wrong, and the day one of them is corrected
//! the other silently disagrees. So the literal is written **once here**, and each
//! consumer binds it under the name its own vocabulary uses
//! (`domain_export::RNG_STATE = crate::ram_map::RNG_WORD_LO`). The addresses this batch
//! registered are the ones the routine layer actually writes inline; the rest of
//! `domain_export`'s addresses fold in the same way, and until they do their literals
//! are counted by the ledger rather than hidden.
//!
//! # Two numbers that are not addresses
//!
//! [`STACK_PAGE`] is the 6502's own page-one stack, and [`HIGH_BYTE_MASK`] /
//! [`LOW_BYTE_MASK`] are byte surgery on a pointer pair — neither is a Sabotage
//! variable, and both fail the same test the gate asks of a wide literal: *what is
//! this number?* has an answer, so it gets a name.

/// `$42E4`: the power-on RNG word's low byte — the word [`crate::domain_opening_tests`]
/// parks to ride a life on another seed, and the word
/// [`sabotage_domain::DomainSnapshot::rng_state`] carries.
pub(crate) const RNG_WORD_LO: u16 = 0x42e4;
/// `$42E5`: the same word's high byte. The machine draws from the pair before it steps
/// it, which is why a seed has to be installed **before** the opening frame, not after.
pub(crate) const RNG_WORD_HI: u16 = 0x42e5;

/// `$4D5E`: the high bytes of the 192 HIRES line addresses, indexed by a record's row.
/// [`sabotage_domain::HIRES_ROWS`] is the table's length, and
/// [`sabotage_domain::hires_line`] is the same law in the domain.
pub(crate) const HIRES_ROW_HIGH_TABLE: u16 = 0x4d5e;
/// `$4E1E`: the low bytes of the same table. The two tables butt together
/// (`$4D5E + 192 == $4E1E`), which is why an over-row read is a real address rather than
/// a fault — see [`sabotage_domain::line_address_raw`].
pub(crate) const HIRES_ROW_LOW_TABLE: u16 = 0x4e1e;

/// `$42EA`: the angle the barrel has actually reached this frame, as opposed to
/// [`crate::domain_export`]'s desired angle. The one-frame lag between the two is what
/// 【P153a】's score-against-the-previous-ask accounting is measuring.
pub(crate) const CURRENT_GUN_ANGLE: u16 = 0x42ea;
/// `$42E8`: the gun-destroy timer. `$FF` means "whatever retired the bomb just armed the
/// countdown", and the frame's late entry reloads `$64` and decrements — 【P157a】 read
/// those three stores in one frame.
pub(crate) const GUN_DESTROY_TIMER: u16 = 0x42e8;
/// `$42D9`: the frame's delay counter, the byte the key loop and the frame body wind down.
pub(crate) const DELAY_COUNTER: u16 = 0x42d9;
/// `$42EF`: the wave counter, the state that decides which phase the phase table is in.
pub(crate) const WAVE_COUNTER: u16 = 0x42ef;

/// `$6CD5`: which voice row the sound player is sounding (`$80..=$FF` means idle).
/// [`sabotage_domain::advance_sound`] is the player as one transition.
pub(crate) const SOUND_EFFECT: u16 = 0x6cd5;
/// `$6CD6`: the step index inside that voice row.
pub(crate) const SOUND_STEP: u16 = 0x6cd6;

/// `$4345`: the first flier record's first byte (`old_status`). Records are
/// [`crate::domain_export::FLIER_STRIDE`] bytes apart.
pub(crate) const FLIER_BASE: u16 = 0x4345;
/// `$4346`: a flier record's `old_y` — the row its last draw painted, which is where its
/// erase pass goes looking.
pub(crate) const FLIER_OLD_Y: u16 = FLIER_BASE + 1;
/// `$4347`: a flier record's `old_x_column`.
pub(crate) const FLIER_OLD_X_COLUMN: u16 = FLIER_BASE + 2;
/// `$4349`: a flier record's live `status`, four bytes past the mirror pair the erase
/// pass reads.
pub(crate) const FLIER_STATUS: u16 = FLIER_BASE + 4;

/// `$436D`: the first paratrooper record's `status`. Records are
/// [`crate::domain_export::PARA_STRIDE`] bytes apart.
pub(crate) const PARA_BASE: u16 = 0x436d;
/// `$436E`: a para record's `old_status`, the byte its erase leg reads.
pub(crate) const PARA_OLD_STATUS: u16 = PARA_BASE + 1;
/// `$436F`: a para record's column.
pub(crate) const PARA_X: u16 = PARA_BASE + 2;

/// `$43E5`: the ground band's first byte — the dug columns the saboteur walks on.
pub(crate) const GROUND_BASE: u16 = 0x43e5;
/// `$5B2D`: the extra-drop byte the para spawner reads to decide a second drop.
pub(crate) const PARA_EXTRA_DROP: u16 = 0x5b2d;

/// `$585E`: a shrapnel record's column, `$586C` its x velocity, `$5888` its y velocity,
/// `$5896` its status — four parallel arrays, twelve bytes apart per field, which is the
/// layout [`sabotage_domain::Screen::shrapnel_pass`] draws from.
pub(crate) const SHRAPNEL_X_COLUMN: u16 = 0x585e;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_X_VELOCITY: u16 = 0x586c;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_Y_VELOCITY: u16 = 0x5888;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_STATUS: u16 = 0x5896;

/// `$6B51`: a bomb record's live `status` — the byte every retirement path in
/// 【P156a】–【P159a】's list writes, and the one the draw pass' own shell check would
/// write at `$6B06`.
pub(crate) const BOMB_STATUS: u16 = 0x6b51;

/// `$4FF6`: the table mapping a drawn x coordinate to its pixel-within-byte. Paired with
/// [`crate::domain_export::XC_TO_BYTE_TABLE`].
pub(crate) const XC_TO_PIXEL_TABLE: u16 = 0x4ff6;

/// The 6502's stack page: a push writes `$0100 + sp`, so the read the fused layer models
/// at `$0100 | sp` is the machine's own dummy fetch, not a game variable.
pub(crate) const STACK_PAGE: u16 = 0x0100;
/// The high byte of a 16-bit word: `(hi & HIGH_BYTE_MASK) | (lo & LOW_BYTE_MASK)` is how
/// the routine layer rebuilds the address an indirect jump loads from its two vector
/// bytes — byte surgery on a pointer, not an address of its own.
pub(crate) const HIGH_BYTE_MASK: u16 = 0xff00;
/// The low byte of a 16-bit word. See [`HIGH_BYTE_MASK`].
pub(crate) const LOW_BYTE_MASK: u16 = 0x00ff;
