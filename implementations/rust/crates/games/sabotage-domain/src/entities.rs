//! Entity records exported from the compatibility backend.
//!
//! Field order and widths follow the verified layout in
//! `implementations/js/games/sabotage_js/docs/LAYOUT.md`. Raw bytes are kept
//! rather than floats so snapshots compare exactly.

use crate::score::Fixed8x8;

/// One of the eight shell slots (`$42F5 + 9*i`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shell {
    pub active: u8,
    pub x: Fixed8x8,
    pub y: Fixed8x8,
    pub dx: Fixed8x8,
    pub dy: Fixed8x8,
}

impl Shell {
    pub const fn is_active(self) -> bool {
        self.active != 0
    }
}

/// One of the four flier slots (`$4345 + 10*i`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flier {
    pub old_status: u8,
    pub old_y: u8,
    pub old_x_column: u8,
    pub old_x_pixel: u8,
    pub status: u8,
    pub y: u8,
    pub x_column: u8,
    pub x_pixel: u8,
    pub x_velocity: u8,
    pub y_velocity: u8,
}

impl Flier {
    /// Status values: 0=idle, 2=helicopter right, 4=helicopter left,
    /// 6=bomber right, 8=bomber left.
    pub const fn is_active(self) -> bool {
        self.status != 0
    }

    pub const fn is_helicopter(self) -> bool {
        self.status == 2 || self.status == 4
    }

    pub const fn is_bomber(self) -> bool {
        self.status == 6 || self.status == 8
    }
}

/// One of the eight paratrooper slots (`$436D + 5*i`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Para {
    pub status: u8,
    pub old_status: u8,
    pub x: u8,
    pub y: u8,
    pub old_y: u8,
}

impl Para {
    /// `$FF` is free fall without a chute; positive values are an open chute;
    /// other negative values are the pre-chute countdown.
    pub const fn is_active(self) -> bool {
        self.status != 0
    }

    pub const fn is_freefall(self) -> bool {
        self.status == 0xff
    }

    pub const fn is_chute(self) -> bool {
        (self.status as i8) > 0
    }

    pub const fn is_countdown(self) -> bool {
        (self.status as i8) < 0 && self.status != 0xff
    }
}

/// One of the two bomb slots, gathered from the nine parallel arrays at
/// `$6B49..$6B5A` (stride 1 between slots, 2 bytes between fields).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bomb {
    pub old_status: u8,
    pub old_x_lo: u8,
    pub old_x_hi: u8,
    pub old_y: u8,
    pub status: u8,
    pub x_lo: u8,
    pub x_hi: u8,
    pub y: u8,
    pub velocity_index: u8,
}

impl Bomb {
    pub const fn is_active(self) -> bool {
        self.status != 0
    }

    pub const fn is_left(self) -> bool {
        (self.status as i8) < 0
    }

    pub const fn is_right(self) -> bool {
        (self.status as i8) > 0
    }
}

/// One shrapnel slot, gathered from the twelve parallel arrays at `$5850`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shrapnel {
    pub x_pixel_x8: u8,
    pub x_column: u8,
    pub x_velocity: u8,
    pub y: u8,
    pub y_velocity: u8,
    pub status: u8,
    pub color: u8,
    pub old_x_pixel_x8: u8,
    pub old_x_column: u8,
    pub old_y: u8,
    pub old_status: u8,
    pub old_color: u8,
}

impl Shrapnel {
    pub const fn is_active(self) -> bool {
        self.status != 0
    }
}
