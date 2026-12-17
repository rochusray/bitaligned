use crate::{Bit, ops::Bitwise};

#[doc(hidden)]
pub fn panic_index_out_of_bounds(index: u32, bounds: u32) {
    if index >= bounds {
        panic!("Index out of bounds")
    }
}

pub trait BitIndex: Bitwise {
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
