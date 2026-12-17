use crate::{Bit, bits::Bits, ops::BitIndex};

#[derive(Clone, Copy)]
pub struct BitIterator<'a, T: BitIndex> {
    src: &'a T,
    start: u32,
    end: u32,
}

impl<'a, T: BitIndex> IntoIterator for Bits<'a, T> {
    type IntoIter = BitIterator<'a, T>;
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

impl<'a, T: BitIndex> Iterator for BitIterator<'a, T> {
    type Item = Bit;

    #[inline(always)]
    fn count(self) -> usize {
        self.len()
    }

    #[inline]
    fn next(&mut self) -> Option<Bit> {
        (self.start < self.end).then(|| {
            let bit = self.src.read_bit(self.start);
            self.start += 1;
            bit
        })
    }
    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        (n < self.len()).then(|| self.src.read_bit(self.start + n as u32))
    }
}
impl<'a, T: BitIndex> DoubleEndedIterator for BitIterator<'a, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        (self.start < self.end).then(|| {
            let bit = self.src.read_bit(self.end);
            self.end -= 1;
            bit
        })
    }
    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        (n < self.len()).then(|| self.src.read_bit(self.end - n as u32))
    }
}
impl<'a, T: BitIndex> ExactSizeIterator for BitIterator<'a, T> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.end - self.start) as usize
    }
}
