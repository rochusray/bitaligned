use crate::{Bit, sized::BitSized};

mod as_bits;
pub use as_bits::AsBits;
mod iter;
pub use iter::BitIterator;

#[derive(Clone, Copy)]
pub struct Bits<'a, T, const REV: bool> {
    src: &'a T,
    start: u32,
    len: u32,
}
impl<'a, T, const REV: bool> Bits<'a, T, REV> {
    #[inline(always)]
    pub unsafe fn new_unchecked(src: &'a T, start: u32, len: u32) -> Self {
        Self { src, start, len }
    }
    #[inline(always)]
    pub fn len(self) -> u32 {
        self.len
    }
    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
}
impl<'a, T: BitSized, const REV: bool> Bits<'a, T, REV> {
    #[inline]
    pub fn new(src: &'a T, start: u32, len: u32) -> Option<Self> {
        start
            .checked_add(len)
            .and_then(|end| (end <= T::BITS).then(|| Self { src, start, len }))
    }
    #[inline(always)]
    pub fn new_full(src: &'a T) -> Self {
        Self {
            src,
            start: 0,
            len: T::BITS,
        }
    }
}

impl<'a, T> Bits<'a, T, false> {
    #[inline(always)]
    pub fn reverse(self) -> Bits<'a, T, true> {
        Bits {
            src: self.src,
            start: self.start + self.len,
            len: self.len,
        }
    }
}
impl<'a, T> Bits<'a, T, true> {
    #[inline(always)]
    pub fn reverse(self) -> Bits<'a, T, false> {
        Bits {
            src: self.src,
            start: self.start - self.len,
            len: self.len,
        }
    }
}

impl<'a, T, const REV: bool> IntoIterator for Bits<'a, T, REV> {
    type IntoIter = BitIterator<'a, T, REV>;
    type Item = Bit;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        BitIterator { bits: self }
    }
}
