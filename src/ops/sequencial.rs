use crate::ops::{Bitwise, BitwiseAssign};

pub trait SequencialInfo {
    /// The length of bits
    #[must_use]
    fn bits(&self) -> u32;

    /// The amount of zeros, bevore the first one, counted from the most significant bit
    #[must_use]
    fn leading_zeros(&self) -> u32;
    /// The amount of ones, bevore the first zero, counted from the most significant bit
    #[must_use]
    fn leading_ones(&self) -> u32;
    /// The amount of zeros, bevore the first one, counted from the least significant bit
    #[must_use]
    fn trailing_zeros(&self) -> u32;
    /// The amount of ones, bevore the first zero, counted from the least significant bit
    #[must_use]
    fn trailing_ones(&self) -> u32;
    /// The amount of bits required, to store the value from the least significant bit
    #[must_use]
    fn bit_width(&self) -> u32;
    /// The amount of bits set to zero
    #[must_use]
    fn count_zeros(&self) -> u32;
    /// The amount of bits set to one
    #[must_use]
    fn count_ones(&self) -> u32;
}
pub trait Sequencial: Bitwise + SequencialAssign {
    /// Shifts the bits to the left. If n is greater than len, this will result in a all zero slice
    #[must_use]
    #[inline(always)]
    fn shift_left(mut self, n: u32) -> Self {
        self.shift_left_assign(n);
        self
    }
    /// Shifts the bits to the right. If n is greater than len, this will result in a all zero slice
    #[must_use]
    #[inline(always)]
    fn shift_right(mut self, n: u32) -> Self {
        self.shift_right_assign(n);
        self
    }
    /// Shifts the bits to the left, wrapping the shifted bits around to the right side.
    #[must_use]
    #[inline(always)]
    fn rotate_left(mut self, n: u32) -> Self {
        self.rotate_left_assign(n);
        self
    }
    /// Shifts the bits to the right, wrapping the shifted bits around to the right side.
    #[must_use]
    #[inline(always)]
    fn rotate_right(mut self, n: u32) -> Self {
        self.rotate_right_assign(n);
        self
    }
    /// Reverses the order of bits
    #[must_use]
    #[inline(always)]
    fn reverse(mut self) -> Self {
        self.reverse_assign();
        self
    }
}
pub trait SequencialAssign: BitwiseAssign + SequencialInfo {
    /// Shifts the bits in place to the left. If n is greater than len, this will result in a all zero slice
    fn shift_left_assign(&mut self, n: u32);
    /// Shifts the bits in place to the right. If n is greater than len, this will result in a all zero slice
    fn shift_right_assign(&mut self, n: u32);
    /// Shifts the bits in place to the left, wrapping the shifted bits around to the right side.
    fn rotate_left_assign(&mut self, n: u32);
    /// Shifts the bits in place to the right, wrapping the shifted bits around to the right side.
    fn rotate_right_assign(&mut self, n: u32);
    /// Reverses the order of bits in place
    fn reverse_assign(&mut self);
}
