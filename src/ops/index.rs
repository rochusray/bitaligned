use crate::{Bit, ops::sequencial::SequencialInfo};

#[doc(hidden)]
pub fn panic_index_out_of_bounds(index: u32, bounds: u32) {
    if index >= bounds {
        panic!("Index out of bounds")
    }
}
#[doc(hidden)]
pub fn panic_index_unaligned(index: u32, alignment: u32) {
    if index % alignment != 0 {
        panic!("Index unaligned")
    }
}

pub trait BitIndex: SequencialInfo {
    #[must_use]
    fn read_bit(&self, index: u32) -> Bit;
    fn write_bit(&mut self, index: u32, bit: Bit);

    #[inline(always)]
    fn unset_bit(&mut self, index: u32) {
        self.write_bit(index, Bit::ZERO);
    }
    #[inline(always)]
    fn set_bit(&mut self, index: u32) {
        self.write_bit(index, Bit::ONE);
    }
}
