use std::fmt;
use std::ptr::NonNull;

/// 8-bit tag describing a [`Value`]'s type in a [`Header`].
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Tag(pub u8);

impl Tag {
  /// Default tag for records, tuples, arrays, and variant constructors at index 0.
  pub const DEFAULT: Self = Self(0);
  /// Maximum valid tag index for user-defined variant constructors.
  pub const MAX_VARIANT_LIMIT: u8 = 250;

  /// Suspended delimited continuation stack frame.
  pub const CONTINUATION: Self = Self(251);
  /// Interior header for a secondary entry-point inside a [`Tag::CLOSURE`] block.
  pub const INFIX: Self = Self(252);
  /// Primary entry-point to a standalone closure or a mutually recursive closure group.
  pub const CLOSURE: Self = Self(253);

  /// The GC should not scan blocks with or above this tag.
  pub const NO_SCAN: Self = Self(254);
  /// Raw byte buffer for strings, byte arrays and such.
  pub const BYTES: Self = Self(254);
  /// Opaque foreign object wrapping external memory, finalizers and such.
  pub const FOREIGN: Self = Self(255);

  /// Converts a raw [`u8`] discriminant into a variant [`Tag`] if it is within
  /// [`Tag::MAX_VARIANT_LIMIT`].
  #[inline(always)]
  pub const fn from_u8_as_variant(tag: u8) -> Option<Self> {
    if tag <= Self::MAX_VARIANT_LIMIT {
      Some(Self(tag))
    } else {
      None
    }
  }

  /// Checks if this [`Tag`] is [`Tag::DEFAULT`] or a user-defined variant constructor.
  #[inline(always)]
  pub const fn is_variant(self) -> bool {
    self.0 <= Self::MAX_VARIANT_LIMIT
  }

  /// Checks if this [`Tag`] marks a closure entry-point.
  #[inline(always)]
  pub const fn is_closure(self) -> bool {
    matches!(self, Self::CLOSURE | Self::INFIX)
  }

  /// Checks if the GC should skip scanning blocks associated with this [`Tag`].
  #[inline(always)]
  pub const fn is_no_scan(self) -> bool {
    self.0 >= Self::NO_SCAN.0
  }
}

impl fmt::Display for Tag {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match *self {
      Self::DEFAULT => f.write_str("DEFAULT"),
      Self::CONTINUATION => f.write_str("CONTINUATION"),
      Self::INFIX => f.write_str("INFIX"),
      Self::CLOSURE => f.write_str("CLOSURE"),
      Self::BYTES => f.write_str("BYTES"),
      Self::FOREIGN => f.write_str("FOREIGN"),
      Self(tag) => write!(f, "VARIANT({tag})"),
    }
  }
}

/// 64-bit header describing a [`Value`].
#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Header(pub u64);

impl Header {
  pub const MAX_PAYLOAD_LIMIT: u64 = (1 << 56) - 1;

  #[inline]
  /// Creates a new header with a 56-bit `payload` and an 8-bit [`Tag`].
  pub const fn new(payload: u64, tag: Tag) -> Self {
    debug_assert!(payload <= Self::MAX_PAYLOAD_LIMIT);
    Self((payload << 8) | (tag.0 as u64))
  }

  /// Extracts the 56-bit `payload` in words of this [`Header`].
  #[inline(always)]
  pub const fn payload(self) -> u64 {
    self.0 >> 8
  }

  /// Extracts the 8-bit [`Tag`] of this [`Header`].
  #[inline(always)]
  pub const fn tag(self) -> Tag {
    Tag((self.0 & 0xFF) as u8)
  }
}

#[repr(transparent)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Value(pub NonNull<u8>);

impl Value {
  /// Constructs a [`Value`] from a raw pointer.
  ///
  /// # SAFETY
  /// `ptr` must be non-null, 8-byte aligned, and preceded by a valid [`Header`] at `ptr - 8`.
  #[inline]
  pub const unsafe fn from_raw_pointer(ptr: *mut u8) -> Self {
    Self(unsafe { NonNull::new_unchecked(ptr) })
  }

  /// Constructs a [`Value`] from the raw start address of an allocation where the [`Header`] sits.
  ///
  /// # SAFETY
  /// `alloc_ptr` must be non-null, 8-byte aligned, and point to an initialized [`Header`].
  #[inline]
  pub const unsafe fn from_allocation_pointer(alloc_ptr: *mut u8) -> Self {
    Self(unsafe { NonNull::new_unchecked(alloc_ptr.add(size_of::<Header>())) })
  }

  /// Returns the underlying [`NonNull<u8>`] pointing to byte 0 of the payload.
  #[inline(always)]
  pub const fn as_non_null(self) -> NonNull<u8> {
    self.0
  }

  /// Returns a raw mutable pointer to byte 0 of the payload.
  #[inline(always)]
  pub const fn as_ptr(self) -> *mut u8 {
    self.0.as_ptr()
  }

  /// Returns a raw mutable pointer to the start of the underlying allocation where the [`Header`]
  /// sits.
  #[inline(always)]
  pub const fn allocation_ptr(self) -> *mut u8 {
    unsafe { self.as_ptr().sub(size_of::<Header>()) }
  }

  /// Returns a raw pointer to the [`Header`] preceding this [`Value`].
  #[inline(always)]
  pub const fn header_ptr(self) -> *const Header {
    self.allocation_ptr().cast::<Header>()
  }

  /// Returns the [`Header`] of this [`Value`].
  #[inline(always)]
  pub const fn header(self) -> Header {
    unsafe { *self.header_ptr() }
  }
}
