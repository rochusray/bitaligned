use crate::{Bit, sized::BitSized};

mod as_bits;
pub use as_bits::{AsBits, AsMutBits};
mod iter;
pub use iter::BitIterator;

#[derive(Clone, Copy)]
pub struct Bits<'a, T: Sized> {
    src: &'a T,
    offset: u32,
    len: u32,
}
impl<'a, T: Sized> Bits<'a, T> {
    #[inline(always)]
    pub unsafe fn new_unchecked(src: &'a T, offset: u32, len: u32) -> Self {
        Self { src, offset, len }
    }
    #[inline(always)]
    pub fn len(self) -> u32 {
        self.len - self.offset
    }
    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.offset >= self.len
    }
}
impl<'a, T: BitSized> Bits<'a, T> {
    #[inline]
    pub fn new(src: &'a T, offset: u32, len: u32) -> Option<Self> {
        offset
            .checked_add(len)
            .and_then(|end| (end <= T::BITS).then(|| Self { src, offset, len }))
    }
    #[inline(always)]
    pub fn new_full(src: &'a T) -> Self {
        Self {
            src,
            offset: 0,
            len: T::BITS,
        }
    }
}
impl<'a, T: Sized> IntoIterator for Bits<'a, T> {
    type IntoIter = BitIterator<'a, T>;
    type Item = Bit;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        BitIterator { bits: self }
    }
}

pub struct MutBits<'a, T: Sized> {
    src: &'a mut T,
    offset: u32,
    len: u32,
}
impl<'a, T: Sized> MutBits<'a, T> {
    #[inline(always)]
    pub unsafe fn new_unchecked(src: &'a mut T, offset: u32, len: u32) -> Self {
        Self { src, offset, len }
    }

    #[inline(always)]
    pub fn as_bits(self) -> Bits<'a, T> {
        unsafe { Bits::new_unchecked(self.src, self.offset, self.len) }
    }
}
impl<'a, T: BitSized> MutBits<'a, T> {
    #[inline]
    pub fn new(src: &'a mut T, offset: u32, len: u32) -> Option<Self> {
        offset
            .checked_add(len)
            .and_then(|end| (end <= T::BITS).then(|| Self { src, offset, len }))
    }
    #[inline(always)]
    pub fn new_full(src: &'a mut T) -> Self {
        Self {
            src,
            offset: 0,
            len: T::BITS,
        }
    }
}
impl<'a, T: Sized> IntoIterator for MutBits<'a, T> {
    type IntoIter = BitIterator<'a, T>;
    type Item = Bit;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.as_bits().into_iter()
    }
}
