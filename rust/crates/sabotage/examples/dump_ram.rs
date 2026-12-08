use sabotage::{Sabotage, KEYLOOP, MAIN};
use std::fs;

fn main() {
    let rom = fs::read(
        std::env::args()
            .nth(1)
            .unwrap_or("/tmp/sabotage_zip/Sabotage".into()),
    )
    .unwrap();
    let want_frame: u64 = std::env::args()
        .nth(2)
        .unwrap_or("1".into())
        .parse()
        .unwrap();
    let mut m = Sabotage::from_rom(&rom).unwrap();
    let mut injected = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
    while steps < 1_000_000_000 {
        let pc = m.machine.cpu.pc;
        if pc == KEYLOOP && !injected {
            m.key_down(b'Y');
            injected = true;
        }
        if pc == MAIN {
            if frame > 0 && frame == want_frame {
                fs::write("/tmp/rust_ram.bin", m.machine.ram()).unwrap();
                eprintln!(
                    "frame {} pc ${:04X} cycles {}",
                    frame, pc, m.machine.bus.accesses
                );
                return;
            }
            frame += 1;
        }
        m.step();
        steps += 1;
    }
}
