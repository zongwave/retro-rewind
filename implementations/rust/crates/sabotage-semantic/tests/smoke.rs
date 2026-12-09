//! Zero-ROM smoke tests: the committed semantic tables must boot, render a
//! title screen, accept a start key and keep running the game loop without
//! any ROM image or golden file.

use sabotage_semantic::{SemanticMachine, KEYLOOP, MAIN};

fn lit_pixels(fb: &[u8]) -> usize {
    fb.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] | px[1] | px[2] != 0)
        .count()
}

#[test]
fn boots_renders_and_starts() {
    let mut game = SemanticMachine::new();
    let pc = game.boot_to_title(Some(1234));
    assert_eq!(
        pc, KEYLOOP,
        "cold start should settle on the title key loop"
    );
    assert_eq!(
        game.high_score(),
        1234,
        "seeded high score must survive warm init"
    );
    assert_eq!(game.current_score(), 0);

    let lit = lit_pixels(game.render());
    assert!(
        lit > 500,
        "title screen should contain visible pixels, got {lit}"
    );

    game.key_down(b'Y');
    let mut pc = game.run_frame(400_000);
    game.key_up();
    assert_eq!(pc, MAIN, "start key should enter the game loop");

    game.set_paddle(0, 0.4);
    game.set_fire(true);
    for frame in 0..200 {
        pc = game.run_frame(400_000);
        assert!(
            pc == MAIN || pc == KEYLOOP,
            "frame {frame} left the game loop at ${pc:04X}"
        );
        if pc == KEYLOOP {
            break;
        }
    }
    assert!(
        lit_pixels(game.render()) > 500,
        "gameplay should stay visible"
    );
}
