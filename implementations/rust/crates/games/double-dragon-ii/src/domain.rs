//! Domain vocabulary: what the game *is*, independent of any 6502 detail.
//!
//! Evidence sources are cited per item; `dd2-trace/v1` is the contract in
//! `specs/gamediff/README.md`.

/// One joypad, tape bit order (A=bit0 … Right=bit7), same as every tape in
/// `workshop/tapes/`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Pad(pub u8);

impl Pad {
    pub const A: u8 = 1 << 0;
    pub const B: u8 = 1 << 1;
    pub const SELECT: u8 = 1 << 2;
    pub const START: u8 = 1 << 3;
    pub const UP: u8 = 1 << 4;
    pub const DOWN: u8 = 1 << 5;
    pub const LEFT: u8 = 1 << 6;
    pub const RIGHT: u8 = 1 << 7;

    pub const fn held(self, mask: u8) -> bool {
        self.0 & mask != 0
    }
}

/// Scene mode dispatch gate (trace field `mode`, JS evidence: the whole
/// `scenemode` idiom family gates on it). Only observed values are named;
/// the rest stay opaque on purpose.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SceneMode(pub u8);

impl SceneMode {
    /// RAM uninitialised before first boot (trace pre-boot frames).
    pub const UNINITIALISED: SceneMode = SceneMode(0xFF);
    /// Value held through the whole play tape sampled so far.
    pub const PLAY: SceneMode = SceneMode(0x00);
}

/// A slot's coarse state class. JS evidence: `slot_classifier` writes 0..=0x0A.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SlotState(pub u8);

impl SlotState {
    pub const CLASS_COUNT: u8 = 0x0B;
    pub fn is_class(self) -> bool {
        self.0 < Self::CLASS_COUNT
    }
}

/// 16-bit world coordinate as recorded by the trace (x16 = u16LE of
/// $77,x/$80,x; hi byte <= 3 observed in 60k frames of battle tape).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct WorldPos {
    pub x: u16,
    pub y: u16,
}

/// One entity slot (occupancy bit + position + state class).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Slot {
    pub id: u8,
    pub occupied: bool,
    pub pos: WorldPos,
    pub state: SlotState,
}

/// The seven-slot table: player + entities, stride-1 indexed.
/// Evidence: player = slot 0, enemies/props = slots 1..6 (battle-bot reader).
#[derive(Clone, Copy, Debug, Default)]
pub struct EntityTable {
    pub slots: [Slot; Self::COUNT],
}

impl EntityTable {
    pub const COUNT: usize = 7;
    pub const PLAYER: usize = 0;

    pub fn player(&self) -> Slot {
        self.slots[Self::PLAYER]
    }
    pub fn active(&self) -> impl Iterator<Item = Slot> + '_ {
        self.slots.iter().copied().filter(|s| s.occupied)
    }
}
