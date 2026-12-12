use crate::ops::Bitwise;

pub trait Sequencial: Bitwise {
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

    /// Shifts the bits to the left. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_left(self, n: u32) -> Self;
    /// Shifts the bits in place to the left. If n is greater than len, this will result in a all zero slice
    #[inline]
    fn shift_left_assign(&mut self, n: u32) {
        *self = self.clone().shift_left(n);
    }
    /// Shifts the bits to the right. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_right(self, n: u32) -> Self;
    /// Shifts the bits in place to the right. If n is greater than len, this will result in a all zero slice
    #[inline]
    fn shift_right_assign(&mut self, n: u32) {
        *self = self.clone().shift_right(n);
    }
    /// Shifts the bits to the left, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_left(self, n: u32) -> Self;
    /// Shifts the bits in place to the left, wrapping the shifted bits around to the right side.
    #[inline]
    fn rotate_left_assign(&mut self, n: u32) {
        *self = self.clone().rotate_left(n);
    }
    /// Shifts the bits to the right, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_right(self, n: u32) -> Self;
    /// Shifts the bits in place to the right, wrapping the shifted bits around to the right side.
    #[inline]
    fn rotate_right_assign(&mut self, n: u32) {
        *self = self.clone().rotate_right(n);
    }
    /// Reverses the order of bits
    #[must_use]
    fn reverse(self) -> Self;
    /// Reverses the order of bits in place
    #[inline]
    fn reverse_assign(&mut self) {
        *self = self.clone().reverse();
    }
}
