//! Storage layout classification.

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
/// Different kinds of storage layouts available in Miru.
pub enum Kind {
  /// For everything zero sized.
  Void = 0,
  /// A 64-bit pointer to a uniform value.
  Value = 1,
  /// Raw 8 bits that back `u8` and `i8`.
  Bits8 = 2,
  /// Raw 16 bits that back `u16` and `i16`.
  Bits16 = 3,
  /// Raw 32 bits that back `u32` and `i32`.
  Bits32 = 4,
  /// Raw 64 bits that back `u64`, `i64`, and 64-bit machine words.
  Bits64 = 5,
  /// IEEE-754 `f32` single-precision.
  Float32 = 6,
  /// IEEE-754 `f64` double-precision.
  Float64 = 7,
  /// 128-bit SIMD vector value.
  Vec128 = 8,
  /// 256-bit SIMD vector value.
  Vec256 = 9,
  /// 512-bit SIMD vector value.
  Vec512 = 10,
}

impl Kind {
  /// Converts a raw [`u8`] discriminant into a [`Kind`].
  #[inline]
  pub const fn from_u8(num: u8) -> Option<Self> {
    match num {
      0 => Some(Self::Void),
      1 => Some(Self::Value),
      2 => Some(Self::Bits8),
      3 => Some(Self::Bits16),
      4 => Some(Self::Bits32),
      5 => Some(Self::Bits64),
      6 => Some(Self::Float32),
      7 => Some(Self::Float64),
      8 => Some(Self::Vec128),
      9 => Some(Self::Vec256),
      10 => Some(Self::Vec512),
      _ => None,
    }
  }

  /// Returns the size in bytes required for this [`Kind`].
  #[inline]
  pub const fn size(self) -> u64 {
    match self {
      Self::Void => 0,
      Self::Bits8 => 1,
      Self::Bits16 => 2,
      Self::Bits32 | Self::Float32 => 4,
      Self::Value | Self::Bits64 | Self::Float64 => 8,
      Self::Vec128 => 16,
      Self::Vec256 => 32,
      Self::Vec512 => 64,
    }
  }

  /// Returns the memory alignment in bytes required for this [`Kind`].
  #[inline]
  pub const fn alignment(self) -> u64 {
    match self {
      Self::Void => 1,
      _ => self.size(),
    }
  }

  /// Checks if this [`Kind`] is [`Kind::Value`].
  #[inline]
  pub const fn is_value(self) -> bool {
    matches!(self, Self::Value)
  }
}
