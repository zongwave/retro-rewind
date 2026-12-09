//! ROM-backed smoke tests: boot to the title, render it, and exercise the
//! high-score seed without requiring a display server.

use std::fs;
use std::path::Path;

use sabotage::{read_bcd, write_bcd, Sabotage, KEYLOOP, MAIN};

#[test]
fn bcd_roundtrip() {
    for value in [0u32, 1, 42, 99, 100, 1234, 9999] {
        let (lo, hi) = write_bcd(value);
        assert_eq!(read_bcd(hi) * 100 + read_bcd(lo), value);
    }
    assert_eq!(write_bcd(1234), (0x34, 0x12));
}

#[test]
fn boot_render_and_high_score() {
    let rom_path = std::env::var("SABOTAGE_ROM").unwrap_or_default();
    if rom_path.is_empty() || !Path::new(&rom_path).exists() {
        eprintln!("skip: set SABOTAGE_ROM to the user-supplied 14,080-byte image");
        return;
    }
    let rom = fs::read(&rom_path).expect("read ROM");
    let mut game = Sabotage::from_rom(&rom).expect("load ROM");
    game.boot_to_title(Some(1234));
    assert_eq!(
        game.high_score(),
        1234,
        "warm_init should keep the seeded high score"
    );

    let mut frames = 0;
    for _ in 0..60 {
        let pc = game.run_frame(400_000);
        frames += 1;
        if pc == KEYLOOP {
            break;
        }
    }
    assert!(frames > 0);
    assert!(game.machine.cpu.pc == MAIN || game.machine.cpu.pc == KEYLOOP);

    let fb = game.render();
    let lit = fb
        .chunks_exact(4)
        .filter(|px| px[0] | px[1] | px[2] != 0)
        .count();
    assert!(
        lit > 500,
        "title screen should contain visible pixels, got {lit}"
    );
}
