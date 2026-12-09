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

    /// Map tape bit order to the hardware shift-register byte ($E0 family):
    /// `read_pad_bits` rolls 8 serial bits in MSB-first via ROL, so the
    /// hardware byte is the bit-reversal of the tape order.
    /// Evidenced on the v2 golden (Right tape 0x80 -> $E0 0x01; B 0x02 -> 0x40).
    pub const fn hardware_byte(self) -> u8 {
        self.0.reverse_bits()
    }

    /// Inverse of [`Pad::hardware_byte`].
    pub const fn from_hardware_byte(b: u8) -> Pad {
        Pad(b.reverse_bits())
    }
}

/// Rule R-PAD-1 — in-play pad edge latch (dd2-trace/v2, specs/gamediff).
///
/// In stage play steady state the pad pipeline (read -> merge -> edge ring,
/// JS evidence: `read_pad_bits` + `pad_merge_fe12` + the `$FD93` copy ring)
/// runs every other frame. On a pipeline frame, in tape bit order:
///   `edges = pad & !history; history = pad` —
/// a held press therefore raises exactly one edge; on non-pipeline frames
/// both fields hold. Scope: play steady state only; title/menu/transition
/// frames take different paths and are out of scope for this rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PadLatch {
    /// Newly pressed bits this latch generation (hardware byte = `edges.hardware_byte()`).
    pub edges: Pad,
    /// The pad state at the last pipeline frame (`history.hardware_byte()` ~ $E2).
    pub history: Pad,
    /// Whether the next `tick` runs the pipeline. Cadence phase is machine
    /// state, not a domain law: harnesses anchor it from the golden
    /// (in trace_play1_v2 the pipeline frames are odd).
    pub pipeline_due: bool,
}

impl Default for PadLatch {
    fn default() -> Self {
        PadLatch {
            edges: Pad::default(),
            history: Pad::default(),
            pipeline_due: true,
        }
    }
}

impl PadLatch {
    /// Advance one frame; returns whether the pipeline ran this frame.
    pub fn tick(&mut self, pad: Pad) -> bool {
        if !self.pipeline_due {
            self.pipeline_due = true;
            return false;
        }
        self.pipeline_due = false;
        self.edges = Pad(pad.0 & !self.history.0);
        self.history = pad;
        true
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
