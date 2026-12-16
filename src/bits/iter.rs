use crate::{Bit, bits::Bits, ops::BitIndex};

#[derive(Clone, Copy)]
pub struct BitIterator<'a, T: BitIndex, const REV: bool> {
    src: &'a T,
    start: u32,
    end: u32,
}

impl<'a, T: BitIndex, const REV: bool> IntoIterator for Bits<'a, T, REV> {
    type IntoIter = BitIterator<'a, T, REV>;
    type Item = Bit;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        BitIterator {
            src: self.src,
            start: self.start,
            end: self.start + self.len,
        }
    }
}

impl<'a, T: BitIndex, const REV: bool> Iterator for BitIterator<'a, T, REV> {
    type Item = Bit;

    #[inline(always)]
    fn count(self) -> usize {
        self.len()
    }

    #[inline]
    fn next(&mut self) -> Option<Bit> {
        (self.start < self.end).then(|| {
            if !REV {
                let bit = self.src.read_bit(self.start);
                self.start += 1;
                bit
            } else {
                let bit = self.src.read_bit(self.end);
                self.end -= 1;
                bit
            }
        })
    }
    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        (n < self.len()).then(|| {
            if !REV {
                self.src.read_bit(self.start + n as u32)
            } else {
                self.src.read_bit(self.end - n as u32)
            }
        })
    }
}
impl<'a, T: BitIndex, const REV: bool> DoubleEndedIterator for BitIterator<'a, T, REV> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        (self.start < self.end).then(|| {
            if !REV {
                let bit = self.src.read_bit(self.end);
                self.end -= 1;
                bit
            } else {
                let bit = self.src.read_bit(self.start);
                self.start += 1;
                bit
            }
        })
    }
    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        (n < self.len()).then(|| {
            if !REV {
                self.src.read_bit(self.end - n as u32)
            } else {
                self.src.read_bit(self.start + n as u32)
            }
        })
    }
}
impl<'a, T: BitIndex, const REV: bool> ExactSizeIterator for BitIterator<'a, T, REV> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.end - self.start) as usize
    }
}

impl<'a, T: BitIndex> BitIterator<'a, T, false> {
    #[inline(always)]
    pub fn rev(self) -> BitIterator<'a, T, true> {
        BitIterator {
            src: self.src,
            start: self.start,
            end: self.end,
        }
    }
}
impl<'a, T: BitIndex> BitIterator<'a, T, true> {
    #[inline(always)]
    pub fn rev(self) -> BitIterator<'a, T, false> {
        BitIterator {
            src: self.src,
            start: self.start,
            end: self.end,
        }
    }
}
