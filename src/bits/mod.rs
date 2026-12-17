use crate::sized::BitSized;

mod as_bits;
pub use as_bits::AsBits;
mod iter;
pub use iter::BitIterator;

#[derive(Clone, Copy)]
pub struct Bits<'a, T> {
    src: &'a T,
    start: u32,
    len: u32,
}
impl<'a, T> Bits<'a, T> {
    #[inline(always)]
    pub unsafe fn new_unchecked(src: &'a T, start: u32, len: u32) -> Self {
        Self { src, start, len }
    }
    #[inline(always)]
    pub fn len(&self) -> u32 {
        self.len
    }
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
impl<'a, T: BitSized> Bits<'a, T> {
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
