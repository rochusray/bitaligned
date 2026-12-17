use crate::{Bit, bits::AsBits, ops::Bitwise, sized::BitSized};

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

pub trait BitsIndex<B: AsBits + BitSized + Bitwise>: BitIndex {
    #[must_use]
    fn read_bits(&self, index: u32) -> B;
    #[must_use]
    #[inline]
    fn read_bits_masked(&self, index: u32, mask: &B) -> B {
        self.read_bits(index).and(mask)
    }
    #[inline]
    fn write_bits(&mut self, index: u32, bits: B) {
        self.write_bits_masked(index, bits, &Bit::ONE.splat());
    }
    fn write_bits_masked(&mut self, index: u32, bits: B, mask: &B);

    #[inline]
    fn unset_bits(&mut self, index: u32) {
        self.write_bits(index, Bit::ZERO.splat());
    }
    #[inline]
    fn unset_bits_masked(&mut self, index: u32, mask: &B) {
        self.write_bits_masked(index, Bit::ZERO.splat(), mask);
    }
    #[inline]
    fn set_bits(&mut self, index: u32) {
        self.write_bits(index, Bit::ONE.splat());
    }
    #[inline]
    fn set_bits_masked(&mut self, index: u32, mask: &B) {
        self.write_bits_masked(index, Bit::ONE.splat(), mask);
    }
}
