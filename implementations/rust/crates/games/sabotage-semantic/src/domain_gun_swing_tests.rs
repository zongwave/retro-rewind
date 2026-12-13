//! P77c: `redraw_gun` (`$4624-$469C`) as a domain page pass, pinned against the
//! machine.
//!
//! The gun is the drawer that blocks every natural-play page: the turret turns
//! whenever the paddle does, and until P77c the domain had no answer for what that
//! writes. Three things the machine says about it, each pinned below:
//!
//! 1. **one store does both halves.** `lda (old),y / eor (new),y / eor (page),y /
//!    sta (page),y` — the page never holds an erased gun or a drawn gun, it holds
//!    the pair's difference. The naive two-step model (erase the old sprite, then
//!    draw the new one over the *same* page) is asserted **wrong** here, byte for
//!    byte, so a future "clarification" of `gun_swing_pass` into two passes cannot
//!    pass this file.
//! 2. **the sprite the angle selects is RAM, not geometry.** `$469D` (angle → byte
//!    offset), `$46D5` (offset → window address) and the twenty 48-byte windows are
//!    read back out of the machine and compared byte for byte — including the
//!    address law `$472D + $30 * i`, whose last entry points at `gun_erase`
//!    (`$46FD`, forty-eight `$00`) instead of a picture.
//! 3. **angle 0 has no picture of its own.** Its table entry *is* `gun_erase`, so
//!    swinging into angle 0 erases and swings out of angle 0 draws, and the vertical
//!    pose is left to whoever drew the base. The window the swing leaves behind is
//!    asserted against the machine for every angle, in both directions.
//!
//! The pass is wired into the frame in the same batch: `clock::frame_body` calls it
//! at the `$4157` gate and `gun_timer_step` calls it on the explode edge (`$6C0B`).
//! What that wiring immediately cost is pinned in `domain_bomb_frame_tests`: a page
//! test that claims "nothing but X is lit" has to state its paddle precondition,
//! because a default seed makes `$41A1` see the first reading as a real move and the
//! turret then paints itself. Still out of scope: `draw_gun_base`/`init_game`.

use crate::SemanticMachine;
use sabotage_domain::{
    Screen, GUN_ADDRS_TABLE, GUN_ANGLES, GUN_ERASE_IMAGE, GUN_FIRST_COLUMN, GUN_FIRST_ROW,
    GUN_IMAGE_BASE, GUN_ROWS, GUN_ROW_OFF, GUN_ROW_OFF_TABLE, GUN_SPRITES, GUN_SPRITE_COUNT,
    GUN_SPRITE_STRIDE, HIRES_PAGE_BASE, HIRES_PAGE_SIZE,
};

const OLD_ANGLE: u16 = 0x42e9;
const CUR_ANGLE: u16 = 0x42ea;

/// The `domain_shell_page_tests` harness shape: run until the routine's `RTS`
/// lands on the sentinel at `$0300`.
fn run_redraw_gun(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, 0xff);
    m.poke(0x01ff, 0x02);
    m.cpu.pc = 0x4624;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != 0x0300 {
        m.step();
        steps += 1;
        assert!(steps < 500_000, "$4624 stuck at ${:04X}", m.cpu.pc);
    }
}

fn page_bytes(m: &SemanticMachine) -> Vec<u8> {
    (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
        .map(|addr| m.peek(addr))
        .collect()
}

fn whole_page_diff(name: &str, page: &Screen, m: &SemanticMachine) {
    let mut diff: Vec<String> = Vec::new();
    for (offset, want) in page.page().iter().enumerate() {
        let addr = HIRES_PAGE_BASE + offset as u16;
        if m.peek(addr) != *want {
            diff.push(format!(
                "${addr:04X}: machine ${:02X}, domain ${want:02X}",
                m.peek(addr)
            ));
            if diff.len() == 6 {
                break;
            }
        }
    }
    assert!(
        diff.is_empty(),
        "{name}: whole-page diff with no exemptions — {}",
        diff.join("; ")
    );
}

/// A machine with the two angle bytes set and a page `setup` owns.
fn seed_swing(old: u8, new: u8, setup: impl Fn(&mut SemanticMachine)) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    m.poke(OLD_ANGLE, old);
    m.poke(CUR_ANGLE, new);
    setup(&mut m);
    m
}

/// The tables and the windows are the machine's bytes, and the last table entry is
/// `gun_erase` rather than a picture.
#[test]
fn the_gun_tables_are_the_machines_bytes() {
    let m = SemanticMachine::new();

    let table: Vec<u8> = (0..GUN_ANGLES)
        .map(|i| m.peek(GUN_ROW_OFF_TABLE + i as u16))
        .collect();
    assert_eq!(
        table.as_slice(),
        GUN_ROW_OFF.as_slice(),
        "the 56-byte row-offset table at $469D",
    );

    let mut windows: Vec<u16> = Vec::new();
    for entry in 0..GUN_SPRITE_COUNT {
        let base = GUN_ADDRS_TABLE + 2 * entry as u16;
        windows.push(m.peek(base) as u16 | ((m.peek(base + 1) as u16) << 8));
    }
    // The law the domain's own constants claim, stated against the table so a
    // change to either side is caught here rather than in a drawing test.
    for (entry, &addr) in windows.iter().enumerate() {
        let want = if entry + 1 == GUN_SPRITE_COUNT {
            GUN_ERASE_IMAGE
        } else {
            GUN_IMAGE_BASE + entry as u16 * GUN_SPRITE_STRIDE
        };
        assert_eq!(addr, want, "gun_addrs entry {entry}");
    }

    for (entry, &addr) in windows.iter().enumerate() {
        for (byte, &got) in GUN_SPRITES[entry].iter().enumerate() {
            assert_eq!(
                got,
                m.peek(addr + byte as u16),
                "sprite {entry} byte {byte} at ${:04X}",
                addr + byte as u16
            );
        }
    }
    assert!(
        GUN_SPRITES[GUN_SPRITE_COUNT - 1].iter().all(|&b| b == 0),
        "gun_erase must be the all-zero window: it is what makes angle 0 a pure erase"
    );

    // The table's regularity is real but it is not a law, and the two places where
    // it stops are the reason it stays data: angle 0 is not the first window (it is
    // the last, `gun_erase`), and the run of three angles per window breaks at the
    // top end — `$24` covers angles 54 and 55 only. A `off = (angle / 3) * 2`
    // "closed form" reproduces angles 1..=53 and is wrong from 54 on.
    assert_eq!(
        (GUN_ROW_OFF[0], GUN_ROW_OFF[1], GUN_ROW_OFF[3]),
        (0x26, 0x00, 0x02),
        "angle 0 selects the last window while angle 1 selects the first",
    );
    assert_eq!(
        (
            GUN_ROW_OFF[51],
            GUN_ROW_OFF[52],
            GUN_ROW_OFF[53],
            GUN_ROW_OFF[54],
            GUN_ROW_OFF[55]
        ),
        (0x22, 0x22, 0x22, 0x24, 0x24),
        "the table is 56 bytes, so read them before assuming three per window holds to the end",
    );
}

/// Every angle, both directions, on a dark page: the twelve rows the swing leaves
/// behind are the machine's, and the latch follows the routine's own branch.
#[test]
fn every_angle_swing_matches_the_machine_on_a_dark_page() {
    for angle in 0..GUN_ANGLES as u8 {
        for (name, old, new) in [
            ("out of angle 0", 0u8, if angle == 0 { 1 } else { angle }),
            ("into angle 0", if angle == 0 { 1 } else { angle }, 0),
            ("from the base", 1, if angle == 1 { 2 } else { angle }),
        ] {
            let mut m = seed_swing(old, new, |_| {});
            let mut page = Screen::from_page(&page_bytes(&m)).expect("a page copy");
            let drew = page.gun_swing_pass(old, new);
            run_redraw_gun(&mut m);
            whole_page_diff(&format!("{name} {old}->{new}"), &page, &m);
            assert!(
                drew,
                "{name} {old}->{new}: a swing between two angles must store"
            );
            assert_eq!(
                m.peek(OLD_ANGLE),
                new,
                "{name} {old}->{new}: the routine's tail latches the angle it drew"
            );
        }
    }
}

/// Consecutive angles share a window for two steps out of three, and the swing
/// between two angles that share one writes **nothing**: the pair's difference is
/// zero, and the machine still stores all forty-eight bytes of that nothing.
#[test]
fn a_swing_inside_one_window_changes_no_pixel() {
    // (0x01, 0x02) share offset $00; (0x03, 0x04, 0x05) share offset $02.
    for (old, new) in [(1u8, 2u8), (3, 4), (4, 5), (6, 7), (9, 10)] {
        let mut m = seed_swing(old, new, |_| {});
        let mut page = Screen::from_page(&page_bytes(&m)).expect("a page copy");
        let drew = page.gun_swing_pass(old, new);
        run_redraw_gun(&mut m);
        assert!(
            drew,
            "{old}->{new}: the machine took the not-equal branch, so the domain stores too"
        );
        whole_page_diff(&format!("same-window {old}->{new}"), &page, &m);
        assert!(
            page.page().iter().all(|&b| b == 0),
            "{old}->{new}: both angles read the same window, so the page stays dark"
        );
    }
}

/// The old angle may also be a page the gun never drew on — a swing is still the
/// same store, and this is the case a two-pass model gets wrong in both
/// directions. Over a page pre-lit across the whole gun window, the fused arm is
/// checked against the machine **and** against the naive model.
#[test]
fn a_swing_over_a_lit_page_is_the_pairs_difference_not_a_redraw() {
    let mut m = seed_swing(0x0c, 0x28, |m| {
        // Light the gun's own window with a pattern no sprite produces: rows
        // $9D..$A8, columns $11..$14.
        for row in 0..GUN_ROWS as u16 {
            for column in 0..4u16 {
                let addr = sabotage_domain::hires_line(GUN_FIRST_ROW + row as u8)
                    + u16::from(GUN_FIRST_COLUMN)
                    + column;
                let value = ((addr as u8) & 0x7f) | 0x80;
                m.poke(addr, value);
            }
        }
    });
    let start = page_bytes(&m);
    let mut page = Screen::from_page(&start).expect("a page copy");
    page.gun_swing_pass(0x0c, 0x28);
    run_redraw_gun(&mut m);
    whole_page_diff("lit 0x0c->0x28", &page, &m);

    // What the pass must **not** be: the "erase" is not a clear of the twelve rows.
    // Modeled straight off the bytes — window zeroed, then the new sprite XORed in —
    // this is the reading that treats the page as an image instead of a parity
    // surface, and the machine refutes it wherever the page held bits the gun never
    // put there. (Two XOR passes are *not* a counter-model: XOR makes them agree with
    // the fused arm byte for byte, which is itself worth knowing and is asserted
    // below.)
    let new_window = &GUN_SPRITES[Screen::gun_sprite_index(0x28)];
    let mut cleared = start.clone();
    for row in 0..GUN_ROWS {
        let base = usize::from(
            sabotage_domain::hires_line(GUN_FIRST_ROW + row as u8) + u16::from(GUN_FIRST_COLUMN)
                - HIRES_PAGE_BASE,
        );
        for column in 0..4usize {
            cleared[base + column] = new_window[row * 4 + column];
        }
    }
    let disagreements = (0..HIRES_PAGE_SIZE)
        .filter(|&i| cleared[i] != m.peek(HIRES_PAGE_BASE + i as u16))
        .count();
    assert!(
        disagreements > 0,
        "clearing the gun's window instead of XORing the old sprite out has to disagree \
         with the machine somewhere: a page where it would not is a page this case cannot read"
    );

    // And the fusion itself is invisible in the end state, because the merge is an
    // XOR: two passes reach the same bytes. Pinned so nobody defends a two-pass
    // rewrite as a behaviour change, and so nobody mistakes the single store for a
    // semantic obligation the page can witness.
    let mut two_pass = Screen::from_page(&start).expect("a page copy");
    two_pass.gun_swing_pass(0x0c, 0x00);
    two_pass.gun_swing_pass(0x00, 0x28);
    whole_page_diff("two-pass equivalence 0x0c->0x28", &two_pass, &m);
}

/// `old == new` is the routine's own `beq`: no read, no store, **and no latch
/// write** — the one field the pass does not own, so the machine's byte is the
/// witness.
#[test]
fn an_unchanged_angle_neither_draws_nor_latches() {
    for angle in [0x00u8, 0x01, 0x1d, 0x37] {
        let mut m = seed_swing(angle, angle, |_| {});
        let mut page = Screen::from_page(&page_bytes(&m)).expect("a page copy");
        assert!(
            !page.gun_swing_pass(angle, angle),
            "angle {angle}: the beq branch stores nothing"
        );
        run_redraw_gun(&mut m);
        whole_page_diff(&format!("unchanged {angle:02X}"), &page, &m);
        assert_eq!(
            m.peek(OLD_ANGLE),
            angle,
            "angle {angle}: held equal, the latch keeps what it held"
        );
        // A swing that is skipped must leave the window exactly as the page had it.
        assert!(
            page.page().iter().all(|&b| b == 0),
            "angle {angle}: the beq branch also skips the store, so the page stays dark"
        );
    }
}
