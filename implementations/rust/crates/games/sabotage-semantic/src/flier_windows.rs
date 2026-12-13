//! P77d: resolving the machine's flier sprite windows out of RAM.
//!
//! The domain's frame takes those windows as a **caller-resolved** input
//! (`PageFrame::flier_bitmaps`): the shell's parity test `$68C2-$68D8` reads them
//! through a pointer the routine builds from two RAM tables, and nothing in the
//! records lets the domain rebuild it. Three fixtures resolved that pointer by
//! hand; this is that law in one place, so a frame harness that actually flies
//! things can build a `PageFrame` without copying it a fourth time.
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
//! is also why the pointer moves whenever `old_x_pixel` steps.
//!
//! A slot with `status == 0` or `old_status == 0` has **no** window: the machine
//! never forms the pointer for it, so [`flier_sprite_ptr`] says `None` and the
//! caller's dark fill stands for "no sprite" instead of pretending to be data.
//!
//! Two widths are in use because two routines ask: the shell's `$68C2` parity test
//! reads [`FLIER_SUB_IMAGE`] bytes, the shrapnel's `$5552` test reads the whole
//! [`FLIER_BMP_WINDOW`].

use sabotage_domain::{Flier, FLIER_BMP_WINDOW, FLIER_SLOTS, FLIER_SUB_IMAGE};

/// `$641F` — the flier sprite address table, two bytes per `old_status`.
const FLIER_ADDRS: u16 = 0x641f;
/// `$6418` — the per-`old_x_pixel` sub-image offset added to that address.
const FLIER_BMP_OFF: u16 = 0x6418;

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
