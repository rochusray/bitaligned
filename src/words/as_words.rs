use crate::{
    ops::{BitIndex, Bitwise, Sequencial},
    sized::BitSized,
};

#[doc(hidden)]
pub trait AsWords {
    type Iter: IntoIterator<Item: AsWords + Copy + BitSized + Bitwise + BitIndex + Sequencial>;
    type IterU8: IntoIterator<Item = u8>;
    type IterU16: IntoIterator<Item = u16>;
    type IterU32: IntoIterator<Item = u32>;
    type IterU64: IntoIterator<Item = u64>;
    type IterU128: IntoIterator<Item = u128>;

    #[must_use]
    #[doc(hidden)]
    fn as_primitive(self) -> Self::Iter;
    #[must_use]
    #[doc(hidden)]
    fn as_primitive_8(self) -> Self::IterU8;
    #[must_use]
    #[doc(hidden)]
    fn as_primitive_16(self) -> Self::IterU16;
    #[must_use]
    #[doc(hidden)]
    fn as_primitive_32(self) -> Self::IterU32;
    #[must_use]
    #[doc(hidden)]
    fn as_primitive_64(self) -> Self::IterU64;
    #[must_use]
    #[doc(hidden)]
    fn as_primitive_128(self) -> Self::IterU128;

    #[must_use]
    #[doc(hidden)]
    fn from_primitive(primitive: Self::Iter) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_primitive_8(primitive: Self::IterU8) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_primitive_16(primitive: Self::IterU16) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_primitive_32(primitive: Self::IterU32) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_primitive_64(primitive: Self::IterU64) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_primitive_128(primitive: Self::IterU128) -> Self;
}

impl AsWords for i8 {
    type Iter = [u8; 1];
    type IterU8 = [u8; 1];
    type IterU16 = [u16; 1];
    type IterU32 = [u32; 1];
    type IterU64 = [u64; 1];
    type IterU128 = [u128; 1];

    #[inline(always)]
    fn as_primitive(self) -> Self::Iter {
        u8::as_primitive(self as u8)
    }
    #[inline(always)]
    fn as_primitive_8(self) -> Self::IterU8 {
        u8::as_primitive_8(self as u8)
    }
    #[inline(always)]
    fn as_primitive_16(self) -> Self::IterU16 {
        u8::as_primitive_16(self as u8)
    }
    #[inline(always)]
    fn as_primitive_32(self) -> Self::IterU32 {
        u8::as_primitive_32(self as u8)
    }
    #[inline(always)]
    fn as_primitive_64(self) -> Self::IterU64 {
        u8::as_primitive_64(self as u8)
    }
    #[inline(always)]
    fn as_primitive_128(self) -> Self::IterU128 {
        u8::as_primitive_128(self as u8)
    }

    #[inline(always)]
    fn from_primitive(primitive: Self::Iter) -> Self {
        u8::from_primitive(primitive) as i8
    }
    #[inline(always)]
    fn from_primitive_8(primitive: Self::IterU8) -> Self {
        u8::from_primitive_8(primitive) as i8
    }
    #[inline(always)]
    fn from_primitive_16(primitive: Self::IterU16) -> Self {
        u8::from_primitive_16(primitive) as i8
    }
    #[inline(always)]
    fn from_primitive_32(primitive: Self::IterU32) -> Self {
        u8::from_primitive_32(primitive) as i8
    }
    #[inline(always)]
    fn from_primitive_64(primitive: Self::IterU64) -> Self {
        u8::from_primitive_64(primitive) as i8
    }
    #[inline(always)]
    fn from_primitive_128(primitive: Self::IterU128) -> Self {
        u8::from_primitive_128(primitive) as i8
    }
}
impl AsWords for u8 {
    type Iter = [u8; 1];
    type IterU8 = [u8; 1];
    type IterU16 = [u16; 1];
    type IterU32 = [u32; 1];
    type IterU64 = [u64; 1];
    type IterU128 = [u128; 1];

    #[inline(always)]
    fn as_primitive(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn as_primitive_8(self) -> Self::IterU8 {
        [self]
    }
    #[inline(always)]
    fn as_primitive_16(self) -> Self::IterU16 {
        [self as u16]
    }
    #[inline(always)]
    fn as_primitive_32(self) -> Self::IterU32 {
        [self as u32]
    }
    #[inline(always)]
    fn as_primitive_64(self) -> Self::IterU64 {
        [self as u64]
    }
    #[inline(always)]
    fn as_primitive_128(self) -> Self::IterU128 {
        [self as u128]
    }

    #[inline(always)]
    fn from_primitive(primitive: Self::Iter) -> Self {
        primitive[0]
    }
    #[inline(always)]
    fn from_primitive_8(primitive: Self::IterU8) -> Self {
        primitive[0]
    }
    #[inline(always)]
    fn from_primitive_16(primitive: Self::IterU16) -> Self {
        primitive[0] as u8
    }
    #[inline(always)]
    fn from_primitive_32(primitive: Self::IterU32) -> Self {
        primitive[0] as u8
    }
    #[inline(always)]
    fn from_primitive_64(primitive: Self::IterU64) -> Self {
        primitive[0] as u8
    }
    #[inline(always)]
    fn from_primitive_128(primitive: Self::IterU128) -> Self {
        primitive[0] as u8
    }
}
