//! Packed BCD scores and 8.8 fixed-point words used by Sabotage.

/// Two-byte packed BCD score, low byte first.
///
/// The original stores the current score at `$42EB/$42EC` and the high score
/// at `$42E6/$42E7`. Keeping the raw pair lets the domain model round-trip a
/// snapshot without re-encoding and preserves invalid values for diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bcd16 {
    pub lo: u8,
    pub hi: u8,
}

impl Bcd16 {
    pub const ZERO: Self = Self { lo: 0, hi: 0 };

    pub const fn new(lo: u8, hi: u8) -> Self {
        Self { lo, hi }
    }

    /// Decode the packed pair as a decimal value in `0..=9999`.
    ///
    /// Invalid nibbles are decoded arithmetically rather than rejected so a
    /// corrupt snapshot remains observable; use [`Self::is_valid`] to check.
    pub fn value(self) -> u16 {
        u16::from(decode_byte(self.hi)) * 100 + u16::from(decode_byte(self.lo))
    }

    /// Encode a decimal value, wrapping modulo 10000 like the original
    /// four-digit score display.
    pub fn from_value(value: u16) -> Self {
        let value = value % 10_000;
        Self {
            lo: encode_byte((value % 100) as u8),
            hi: encode_byte((value / 100) as u8),
        }
    }

    /// Both bytes contain only decimal nibbles.
    pub const fn is_valid(self) -> bool {
        self.lo & 0x0f <= 9 && self.lo >> 4 <= 9 && self.hi & 0x0f <= 9 && self.hi >> 4 <= 9
    }
}

const fn decode_byte(byte: u8) -> u8 {
    (byte >> 4) * 10 + (byte & 0x0f)
}

const fn encode_byte(value: u8) -> u8 {
    ((value / 10) << 4) | (value % 10)
}

/// A 16-bit word interpreted as 8.8 fixed point.
///
/// Shell positions and velocities use this representation; the high byte is
/// the whole part round-tripped through the original's signed arithmetic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fixed8x8 {
    pub hi: u8,
    pub lo: u8,
}

impl Fixed8x8 {
    pub const fn new(hi: u8, lo: u8) -> Self {
        Self { hi, lo }
    }

    pub const fn from_raw(raw: u16) -> Self {
        Self {
            hi: (raw >> 8) as u8,
            lo: raw as u8,
        }
    }

    pub const fn raw(self) -> u16 {
        ((self.hi as u16) << 8) | self.lo as u16
    }

    pub const fn as_i16(self) -> i16 {
        self.raw() as i16
    }

    pub const fn whole(self) -> i16 {
        self.as_i16() >> 8
    }

    pub const fn fraction(self) -> u8 {
        self.lo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bcd_round_trip() {
        for value in [0, 1, 9, 10, 99, 100, 1234, 9999] {
            let bcd = Bcd16::from_value(value);
            assert!(bcd.is_valid(), "{value} -> {bcd:?}");
            assert_eq!(bcd.value(), value);
        }
    }

    #[test]
    fn bcd_wraps_like_four_digits() {
        assert_eq!(Bcd16::from_value(10_000).value(), 0);
        assert_eq!(Bcd16::from_value(10_234).value(), 234);
    }

    #[test]
    fn fixed_point_round_trip() {
        let f = Fixed8x8::new(0x12, 0x80);
        assert_eq!(f.raw(), 0x1280);
        assert_eq!(f.whole(), 0x12);
        assert_eq!(f.fraction(), 0x80);
        assert_eq!(Fixed8x8::from_raw(f.raw()), f);
        assert_eq!(Fixed8x8::new(0xff, 0x00).as_i16(), -256);
    }
}
