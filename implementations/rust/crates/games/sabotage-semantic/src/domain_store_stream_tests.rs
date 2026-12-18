//! 【P196a】the frame's **page store stream**, compared store by store instead of
//! netted at the boundary.
//!
//! What the rides already say, and what they cannot: since 【P147a】 every frame boundary
//! is byte-identical; since 【P194a】 every byte the board's two page images differ on
//! carries a mark in the domain's write set; since 【P195a】 the frame's *total* number of
//! HIRES stores is equal on both sides. None of those three can see **order**. Two frames
//! can end on the same bytes, with the same store count, and disagree about whether the
//! gun's swing pass ran before the para's sprite — and every assertion written before this
//! module reads green. 【P194a】 named exactly this as the gap it left behind ("the
//! in-frame order and 'which store number' are still invisible"); this module closes it for
//! the write side.
//!
//! # The machine answer
//!
//! [`CensusBus`](crate::domain_rng_arrival_tests::CensusBus) sits under the riding
//! machine's bus, so every page store passes through it carrying its pc.
//! [`Ridden::page_stream`] hands over the frame's stores as page offsets, in the order
//! [`apple2_machine::bus::Bus::write`] saw them: no breakpoint, no sampling, and no fused
//! routine swallowing its own stores ([`crate::SemanticMachine::defuse_routines`] is what
//! makes the pc honest, and 【P195a】 established that window). The domain's half is
//! [`sabotage_domain::Screen::frame_store_stream`], which counts the same **gross**
//! currency: a `STA` lands whether or not the cell changes, and 【P194a】 measured
//! **336,143 of 533,727** of the domain's own marks putting the existing byte back — so
//! the net stream could never be the thing compared.
//!
//! # The second axis: which drawer, not only which byte
//!
//! Equal streams already fix the order. They say nothing about **labels**: the domain's
//! [`sabotage_domain::PageWriter`] is a claim about which drawer made each store, and until
//! now it had only ever been read off the domain's own side. [`SITE_DRAWERS`] spells, pc by
//! pc, which drawer 【P96a】's disassembly census gives each page store to; comparing
//! per-drawer store counts every frame makes that attribution machine-checked instead of a
//! comment in `screen.rs`.
//!
//! # What the quiet life's census says (both pinned below)
//!
//! **31** site pcs paint the page across the 719 ridden frames, and they belong to
//! **five** drawers only — `$544D`/`$5457` shrapnel (201,320 stores), the thirteen-site
//! para sprite (23,904), `$63BA`-`$640C` flier (49,520), `$4665`-`$468F` gun swing (48),
//! `$6C43`-`$6C51` gun base (18). That is the whole 274,810. A life nobody steers ends at
//! frame 720, long before the wave arms at 4,637, so no bomb ever paints, nobody fires,
//! and the scoreboard never moves: the bomb, shell, muzzle, score and init drawers are
//! **absent by measurement** here, which is a statement about this ride, not proof of
//! those drawers — the rides that shoot own them.
//!
//! What this does **not** prove: cycles. The stream is store *order*, not timing, so the
//! two sides could still interleave differently against anything that is not a page store.
//! Nothing here covers a site natural play never reaches (that is
//! [`crate::domain_page_writer_census_tests`]), and 【P195a】's four unplaced RNG sites
//! remain unplaced: a page store is not an RNG draw.
use crate::domain_rng_arrival_tests::Ridden;
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::{KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{Game, PageWriter, Screen};
use std::collections::BTreeMap;

/// Every page-store site the ride's bus saw, with the domain drawer the disassembly
/// credits it to. 【P96a】's census table already attributes each of these pcs to a routine
/// and a `Screen` method; this is the same attribution in the one shape a store census can
/// compare against — pc → [`PageWriter`]. Measured, not copied from a comment: the witness
/// below panics by name on a pc the table does not credit, so a new store site cannot
/// average itself into an existing drawer.
const SITE_DRAWERS: &[(u16, PageWriter)] = &[
    // `redraw_gun`'s four swing legs.
    (0x4665, PageWriter::GunSwing),
    (0x4673, PageWriter::GunSwing),
    (0x4681, PageWriter::GunSwing),
    (0x468F, PageWriter::GunSwing),
    // `draw_para_no_chute` (five sites) and `draw_para_body` (nine): one domain pass.
    (0x4BEE, PageWriter::Para),
    (0x4BFF, PageWriter::Para),
    (0x4C10, PageWriter::Para),
    (0x4C21, PageWriter::Para),
    (0x4C32, PageWriter::Para),
    (0x4C43, PageWriter::Para),
    (0x4C58, PageWriter::Para),
    (0x4C69, PageWriter::Para),
    (0x4C7A, PageWriter::Para),
    (0x4C8B, PageWriter::Para),
    (0x4CA1, PageWriter::Para),
    (0x4CB7, PageWriter::Para),
    (0x4CCD, PageWriter::Para),
    (0x4CE3, PageWriter::Para),
    // `draw_shrap_frag`: the fragment body both of `UpdateShrapnel`'s passes run.
    (0x544D, PageWriter::Shrapnel),
    (0x5457, PageWriter::Shrapnel),
    // `erase_draw_flier`: both sprite legs, erase and draw alike.
    (0x63BA, PageWriter::Flier),
    (0x63C5, PageWriter::Flier),
    (0x63D0, PageWriter::Flier),
    (0x63DB, PageWriter::Flier),
    (0x63EB, PageWriter::Flier),
    (0x63F6, PageWriter::Flier),
    (0x6401, PageWriter::Flier),
    (0x640C, PageWriter::Flier),
    // `draw_gun_base`: the pedestal's three block rows.
    (0x6C43, PageWriter::GunBase),
    (0x6C4A, PageWriter::GunBase),
    (0x6C51, PageWriter::GunBase),
];

/// The ride's per-drawer store totals, pinned as the quiet life's shape.
const RIDE_DRAWER_TOTALS: &[(PageWriter, u64)] = &[
    (PageWriter::Shrapnel, 201_320),
    (PageWriter::Para, 23_904),
    (PageWriter::Flier, 49_520),
    (PageWriter::GunSwing, 48),
    (PageWriter::GunBase, 18),
];

/// What one ride measured, so each witness can pin the ride it is standing on.
struct Ride {
    /// Frames ridden to the machine's own departure from `MAIN`.
    frames: u32,
    /// Page stores counted on both sides, summed.
    stores: u64,
    /// Per-drawer page stores, summed over the ride.
    by_drawer: [u64; PageWriter::ALL.len()],
}

/// Ride a quiet life with the board stepping the frame and the session ticking its own,
/// running `per_frame` at each boundary while the frame's windows are still open. The one
/// ride behind both witnesses, so they cannot drift into measuring different lives.
fn ride_quiet_life(seed: u32, frames: u32, mut per_frame: impl FnMut(u32, &Ridden, &Game)) -> Ride {
    assert_eq!(
        frames, 719,
        "callers pin this life's length; see the witnesses"
    );
    let _ = seed;
    let mut r = Ridden::attach(boot_quiet_game(0x8ACE));
    let mut game = Game::new(
        r.snapshot(),
        Screen::from_page(&r.page()).expect("board page"),
    );
    game.arm_page_change_log();
    let mut ride = Ride {
        frames: 0,
        stores: 0,
        by_drawer: [0; PageWriter::ALL.len()],
    };
    loop {
        let buttons = r.buttons();
        let _ = game.tick(0, buttons);
        r.begin_frame();
        let pc = r.run_frame(400_000);
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "frame {}: left MAIN to {pc:#06X}, not the key loop",
                ride.frames
            );
            break;
        }
        per_frame(ride.frames, &r, &game);
        ride.stores += u64::try_from(r.page_stream().len()).expect("a frame's stores fit a u64");
        for writer in PageWriter::ALL {
            ride.by_drawer[writer.slot()] += game.page().frame_stores_by_writer(writer);
        }
        ride.frames += 1;
        assert!(ride.frames < 4_000, "the quiet player never died");
    }
    ride
}

/// The frame's page store stream, compared position by position.
#[allow(clippy::cast_possible_truncation)]
fn compare_streams(frame: u32, board: &[u16], domain: &[u16]) {
    assert_eq!(
        board.len(),
        domain.len(),
        "frame {frame}: the machine stored {} page bytes while the session recorded {} - the \
         two streams cannot even be lined up",
        board.len(),
        domain.len()
    );
    if let Some(diverge) = board.iter().zip(domain.iter()).position(|(a, b)| a != b) {
        let window = 6;
        let from = diverge.saturating_sub(window);
        println!(
            "frame {frame} diverges at store {diverge}: machine {:?} / domain {:?}",
            &board[from..(diverge + window).min(board.len())],
            &domain[from..(diverge + window).min(domain.len())]
        );
        panic!(
            "frame {frame}: store number {diverge} is page byte offset {:#06X} on the board \
             and {:#06X} in the session",
            board[diverge], domain[diverge]
        );
    }
}

/// The claim, on the write side: over a whole quiet life the domain's page store stream
/// **is** the machine's — same length every frame, same page byte at every store number.
/// Nothing else in the repo can say this: the page is equal at boundaries, the net byte set
/// is equal per frame, the store count is equal per frame, and all three hold for a model
/// that painted the frame in the wrong order.
#[test]
fn the_pages_store_stream_is_the_machines_store_for_store() {
    let ride = ride_quiet_life(0x8ACE, 719, |frame, r, game| {
        compare_streams(frame, r.page_stream(), game.page().frame_store_stream());
    });
    assert_eq!(ride.frames, 719, "the ridden life changed length");
    assert_eq!(
        ride.stores, 274_810,
        "the ride's page store stream changed size (the same sum 【P195a】 pinned from the \
         other side)"
    );
    println!(
        "store stream: {} frames / {} page stores matched one by one",
        ride.frames, ride.stores
    );
}

/// The second axis: each drawer's **store count** per frame equals the machine's stores at
/// the pcs that drawer is credited with. Equal streams (the witness above) say the order is
/// right; this says the **attribution** is right — the domain's `PageWriter` labels are the
/// machine's own pc groups, not a story the drawers tell about themselves.
#[test]
fn every_drawers_store_count_is_the_machines_pc_census() {
    let drawers: BTreeMap<u16, PageWriter> = SITE_DRAWERS.iter().copied().collect();
    let ride = ride_quiet_life(0x8ACE, 719, |frame, r, game| {
        let mut machine = [0u64; PageWriter::ALL.len()];
        for (site, count) in r.page_sites() {
            let drawer = drawers.get(site).unwrap_or_else(|| {
                panic!(
                    "frame {frame}: the machine painted the page from ${site:#06X} ({count} \
                     stores) and this table credits that pc to nobody"
                )
            });
            machine[drawer.slot()] += count;
        }
        for writer in PageWriter::ALL {
            let slot = writer.slot();
            assert_eq!(
                machine[slot],
                game.page().frame_stores_by_writer(writer),
                "frame {frame}: drawer {} made {} page stores on the board and {} in the \
                 session",
                writer.name(),
                machine[slot],
                game.page().frame_stores_by_writer(writer)
            );
        }
        // A domain store with no drawer declared would hide in `Untagged`, where the
        // machine table has no entry at all: name it instead of letting the sums close.
        assert_eq!(
            game.page().frame_stores_by_writer(PageWriter::Untagged),
            0,
            "frame {frame}: the session stored page bytes with no drawer declared"
        );
    });
    for (writer, expected) in RIDE_DRAWER_TOTALS {
        assert_eq!(
            ride.by_drawer[writer.slot()],
            *expected,
            "the quiet life's {} drawer changed its store total",
            writer.name()
        );
    }
    for writer in PageWriter::ALL {
        if RIDE_DRAWER_TOTALS.iter().any(|(named, _)| *named == writer) {
            continue;
        }
        assert_eq!(
            ride.by_drawer[writer.slot()],
            0,
            "the quiet life's {} drawer woke up: this life has no law that paints with it, \
             so a non-zero count means a pass moved into a frame that never had it",
            writer.name()
        );
    }
    let sum: u64 = PageWriter::ALL
        .iter()
        .map(|writer| ride.by_drawer[writer.slot()])
        .sum();
    assert_eq!(
        sum, ride.stores,
        "the per-drawer census and the store stream must be the same 274,810 stores"
    );
    println!(
        "drawer census: {} sites / {} drawers / {sum} stores, equal every frame",
        SITE_DRAWERS.len(),
        RIDE_DRAWER_TOTALS.len()
    );
}

/// 【P196a】probe: which pcs actually paint the page on this ride, and how often. Run it
/// with `--ignored` when [`SITE_DRAWERS`] needs refreshing; the witnesses above pin the
/// result, so a stale table fails by name rather than drifting.
#[test]
#[ignore = "probe: prints the ride's page-store sites for refreshing SITE_DRAWERS"]
fn probe_page_store_sites() {
    let mut sites: BTreeMap<u16, u64> = BTreeMap::new();
    let ride = ride_quiet_life(0x8ACE, 719, |_frame, r, _game| {
        for (pc, count) in r.page_sites() {
            *sites.entry(*pc).or_default() += count;
        }
    });
    println!(
        "{} frames; {} page-store sites / {} stores",
        ride.frames,
        sites.len(),
        ride.stores
    );
    for (pc, count) in &sites {
        println!("    ({pc:#06X}, PageWriter::?), // {count} stores");
    }
}
