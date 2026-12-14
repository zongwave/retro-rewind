//! P77d: resolving the machine's flier sprite windows out of RAM.
//!
//! Two parity tests build this pointer from two RAM tables — the shell's
//! `$68C2-$68D8` and the shrapnel's `$5552` — and three frame fixtures used to
//! resolve it by hand, so the law lives here once and a harness that actually
//! flies things can build a `PageFrame` without copying it a fourth time.
//!
//! Resolving it **from RAM** is the point of this module: the domain carries its
//! own copy of the same art (`sabotage_domain::flier_art`, P77s) and its frame
//! now rebuilds the pointer from the live records, so a window read out of the
//! board here is the independent answer the differential needs — and
//! `the_records_only_supply_matches_the_board_frame_after_frame` is what keeps
//! the two copies byte-identical frame after frame.
//!
//! The law, from the machine:
//!
//! ```text
//! ptr = [$641F + old_status] | ([$6420 + old_status] << 8)   ; flier_addrs
//! ptr += [$6418 + old_x_pixel]                               ; flier_bmp_off
//! ```
//!
//! The `old_*` mirror is what makes this a *sprite* window rather than a picture of
//! the record's current pose: the routine reads the art it drew last frame, which
//! is also why the pointer moves whenever `old_x_pixel` steps. That stepping is
//! also why **when** the window is resolved matters: `$628A` re-mirrors the pose
//! before `$52EE` runs, so a window built at the frame entry names last frame's
//! sub-image, and the `$5552` test would read art of a pose the flier no longer
//! holds (P93a — the domain's shrapnel leg resolves live for exactly that reason,
//! while the shell's `$68C2`, which runs before `$628A`, still takes the
//! frame-entry supply).
//!
//! A slot with `status == 0` or `old_status == 0` has **no** window: the machine
//! never forms the pointer for it, so [`flier_sprite_ptr`] says `None` and the
//! caller's dark fill stands for "no sprite" instead of pretending to be data.
//!
//! Two widths are in use because two routines ask: the shell's `$68C2` parity test
//! reads [`FLIER_SUB_IMAGE`] bytes, the shrapnel's `$5552` test reads the whole
//! [`FLIER_BMP_WINDOW`].

use sabotage_domain::{Flier, FlierLegArt, FLIER_BMP_WINDOW, FLIER_SLOTS, FLIER_SUB_IMAGE};

/// `$641F` — the flier sprite address table, two bytes per `old_status`.
pub(crate) const FLIER_ADDRS: u16 = 0x641f;
/// `$6418` — the per-`old_x_pixel` sub-image offset added to that address.
pub(crate) const FLIER_BMP_OFF: u16 = 0x6418;

/// The RAM address slot `record`'s sprite art starts at, or `None` when the slot
/// holds no art the machine would read (`status`/`old_status` zero).
pub(crate) fn flier_sprite_ptr(read: &mut dyn FnMut(u16) -> u8, record: &Flier) -> Option<u16> {
    if record.status == 0 || record.old_status == 0 {
        return None;
    }
    let status = u16::from(record.old_status);
    Some(
        (u16::from(read(FLIER_ADDRS + status)) | (u16::from(read(FLIER_ADDRS + 1 + status)) << 8))
            .wrapping_add(u16::from(read(
                FLIER_BMP_OFF + u16::from(record.old_x_pixel),
            ))),
    )
}

/// The `N` bytes of sprite art at `ptr`, exactly as the machine's `lda (ptr),y`
/// walk would read them.
pub(crate) fn flier_sprite_window<const N: usize>(
    read: &mut dyn FnMut(u16) -> u8,
    ptr: u16,
) -> [u8; N] {
    std::array::from_fn(|index| read(ptr.wrapping_add(index as u16)))
}

/// The pointer `$6368` forms for **one leg**, from that leg's own pair of
/// fields: `flier_addrs[status] + flier_bmp_off[x_pixel]`.
///
/// Unlike [`flier_sprite_ptr`] this resolves a pointer, never a window, and
/// carries no gate: the drawer forms both pointers unconditionally (`$629A` and
/// `$62BA` run whether or not the matching leg later paints) and gates the two
/// legs separately at `$63AC`/`$63DD`. Whether a leg paints is therefore the
/// caller's question — [`Screen::flier_swing_pass`](sabotage_domain::Screen::flier_swing_pass)
/// takes each leg behind its own `Option` — and this function deliberately does
/// not answer it.
///
/// [`flier_sprite_ptr`]: self
pub(crate) fn flier_leg_ptr(read: &mut dyn FnMut(u16) -> u8, status: u8, x_pixel: u8) -> u16 {
    let status = u16::from(status);
    (u16::from(read(FLIER_ADDRS + status)) | (u16::from(read(FLIER_ADDRS + 1 + status)) << 8))
        .wrapping_add(u16::from(read(FLIER_BMP_OFF + u16::from(x_pixel))))
}

/// The art the two `$6368` legs merge for every slot, each side gated the way the
/// routine gates it: `erase` is resolved only when `old_status != 0` (the `$79`
/// test) and `draw` only when `status != 0` (the `$7A` test).
///
/// This is deliberately **not** [`flier_sprite_ptr`]'s rule. That one answers
/// "does a parity test read this slot's window", and both of its conditions are
/// load-bearing there; a retiring record (`status == 0`, `old_status != 0`) has
/// no parity window yet still erases at its last pose, so feeding the frame the
/// combined gate would paint nothing where the machine clears a sprite, and the
/// ghost pixels would survive into every later frame's probe.
pub(crate) fn flier_leg_art(
    read: &mut dyn FnMut(u16) -> u8,
    records: &[Flier; FLIER_SLOTS],
) -> [FlierLegArt; FLIER_SLOTS] {
    std::array::from_fn(|slot| {
        let record = &records[slot];
        let mut leg = |status: u8, x_pixel: u8| -> [u8; FLIER_SUB_IMAGE] {
            if status == 0 {
                return [0; FLIER_SUB_IMAGE];
            }
            let ptr = flier_leg_ptr(read, status, x_pixel);
            flier_sprite_window(read, ptr)
        };
        let erase = leg(record.old_status, record.old_x_pixel);
        let draw = leg(record.status, record.x_pixel);
        FlierLegArt { erase, draw }
    })
}

/// The four windows a frame's parity tests read, dark where the slot holds no
/// sprite — the shape [`PageFrame`](sabotage_domain::PageFrame) and the shrapnel
/// collision legs take.
pub(crate) fn flier_sprite_windows<const N: usize>(
    read: &mut dyn FnMut(u16) -> u8,
    records: &[Flier; FLIER_SLOTS],
) -> [[u8; N]; FLIER_SLOTS] {
    std::array::from_fn(|slot| match flier_sprite_ptr(read, &records[slot]) {
        Some(ptr) => flier_sprite_window(read, ptr),
        None => [0; N],
    })
}

/// The 40-byte windows the shell's `$68C2` parity test reads.
pub(crate) fn flier_sub_images(
    read: &mut dyn FnMut(u16) -> u8,
    records: &[Flier; FLIER_SLOTS],
) -> [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS] {
    flier_sprite_windows(read, records)
}

/// The 95-byte windows the shrapnel's `$5552` test reads.
pub(crate) fn flier_bmp_windows(
    read: &mut dyn FnMut(u16) -> u8,
    records: &[Flier; FLIER_SLOTS],
) -> [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] {
    flier_sprite_windows(read, records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SemanticMachine;

    /// The dead-slot rule the three call sites used to spell out by hand: the
    /// machine never forms a pointer for a slot whose `status` or `old_status` is
    /// zero, so a caller that resolved one anyway would hand the domain art no
    /// frame ever reads.
    #[test]
    fn a_dead_slot_has_no_window() {
        let m = SemanticMachine::new();
        let live = Flier {
            status: 1,
            old_status: 1,
            ..Flier::default()
        };
        let dead_status = Flier {
            status: 0,
            old_status: 1,
            ..Flier::default()
        };
        let dead_mirror = Flier {
            status: 1,
            old_status: 0,
            ..Flier::default()
        };
        let mut read = |addr| m.peek(addr);
        assert!(flier_sprite_ptr(&mut read, &live).is_some());
        for dead in [dead_status, dead_mirror] {
            assert_eq!(flier_sprite_ptr(&mut read, &dead), None);
            assert_eq!(
                flier_sub_images(&mut read, &[dead; FLIER_SLOTS]),
                [[0; FLIER_SUB_IMAGE]; FLIER_SLOTS]
            );
            assert_eq!(
                flier_bmp_windows(&mut read, &[dead; FLIER_SLOTS]),
                [[0; FLIER_BMP_WINDOW]; FLIER_SLOTS]
            );
        }
    }

    /// The two widths are two different routines' asks, not two spellings of one
    /// window: the 40-byte sub-image is a prefix of the 95-byte bitmap the
    /// shrapnel test walks, and both start at the pointer the machine forms.
    /// The two gates are two questions. A retiring record is the case where they
    /// disagree, and it is the case a combined gate gets wrong: the machine still
    /// erases its last pose, so the frame must have that art even though no
    /// parity test reads a window there.
    #[test]
    fn each_leg_is_gated_on_its_own_status() {
        let mut m = SemanticMachine::new();
        let retiring = Flier {
            status: 0,
            old_status: 2,
            ..Flier::default()
        };
        let spawned = Flier {
            status: 2,
            old_status: 0,
            ..Flier::default()
        };
        let dead = Flier::default();
        for (label, record, want_erase, want_draw) in [
            ("retiring", retiring, true, false),
            ("spawned", spawned, false, true),
            ("dead", dead, false, false),
        ] {
            // Give both windows some art so a wrong gate shows up as dark art
            // rather than as a coincidence of the tables.
            for status in [record.status, record.old_status] {
                let ptr = {
                    let mut read = |addr| m.peek(addr);
                    flier_leg_ptr(&mut read, status, 0)
                };
                for k in 0..FLIER_SUB_IMAGE as u16 {
                    m.poke(ptr.wrapping_add(k), 0xa5);
                }
            }
            let mut read = |addr| m.peek(addr);
            // Every slot holds the same record, so every slot must answer the
            // same way: the rule is about the record, not about the index.
            let legs = flier_leg_art(&mut read, &[record; FLIER_SLOTS]);
            for leg in &legs {
                assert_eq!(
                    leg.erase.iter().any(|&byte| byte != 0),
                    want_erase,
                    "{label}: erase leg"
                );
                assert_eq!(
                    leg.draw.iter().any(|&byte| byte != 0),
                    want_draw,
                    "{label}: draw leg"
                );
            }
        }
    }

    #[test]
    fn the_sub_image_is_the_prefix_the_shell_reads() {
        let mut m = SemanticMachine::new();
        let live = Flier {
            status: 1,
            old_status: 1,
            ..Flier::default()
        };
        let ptr = {
            let mut read = |addr| m.peek(addr);
            flier_sprite_ptr(&mut read, &live).expect("a live slot has art")
        };
        m.poke(ptr, 0xa5);
        m.poke(ptr.wrapping_add(FLIER_SUB_IMAGE as u16), 0x5a);
        let mut read = |addr| m.peek(addr);
        let sub = flier_sub_images(&mut read, &[live; FLIER_SLOTS]);
        let wide = flier_bmp_windows(&mut read, &[live; FLIER_SLOTS]);
        assert_eq!(sub[0][0], 0xa5);
        assert_eq!(wide[0][0], 0xa5);
        assert_eq!(wide[0][FLIER_SUB_IMAGE], 0x5a);
        assert_eq!(
            &wide[0][..FLIER_SUB_IMAGE],
            &sub[0][..],
            "one pointer, two widths"
        );
    }
}
