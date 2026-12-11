use crate::Bit;

mod primitives;

#[inline]
fn panic_index_out_of_bounds() -> ! {
    panic!("Index out of bounds")
}

pub trait BitOps: Sized + Clone {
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

    /// Bitwise AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    fn and(self, other: &Self) -> Self;
    /// Bitwise in place AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[inline]
    fn and_assign(&mut self, other: &Self) {
        *self = self.clone().and(other);
    }
    /// Bitwise NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline]
    fn nand(self, other: &Self) -> Self {
        self.and(other).not()
    }
    /// Bitwise in place NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[inline]
    fn nand_assign(&mut self, other: &Self) {
        self.and_assign(other);
        self.not_assign();
    }
    /// Bitwise ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline]
    fn andn(self, other: &Self) -> Self {
        self.and(&other.clone().not())
    }
    /// Bitwise in place ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn andn_assign(&mut self, other: &Self) {
        self.and_assign(&other.clone().not());
    }
    /// Bitwise OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    fn or(self, other: &Self) -> Self;
    /// Bitwise in place OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[inline]
    fn or_assign(&mut self, other: &Self) {
        *self = self.clone().or(other);
    }
    /// Bitwise NOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline]
    fn nor(self, other: &Self) -> Self {
        self.or(other).not()
    }
    /// Bitwise in place ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[inline]
    fn nor_assign(&mut self, other: &Self) {
        self.or_assign(other);
        self.not_assign();
    }
    /// Bitwise ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline]
    fn orn(self, other: &Self) -> Self {
        self.or(&other.clone().not())
    }
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[inline]
    fn orn_assign(&mut self, other: &Self) {
        self.or_assign(&other.clone().not());
    }
    /// Bitwise XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    fn xor(self, other: &Self) -> Self;
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[inline]
    fn xor_assign(&mut self, other: &Self) {
        *self = self.clone().xor(other);
    }
    /// Bitwise XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline]
    fn xnor(self, other: &Self) -> Self {
        self.xor(other).not()
    }
    /// Bitwise in place XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[inline]
    fn xnor_assign(&mut self, other: &Self) {
        self.xor_assign(other);
        self.not_assign();
    }
    /// Bitwise NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    #[must_use]
    fn not(self) -> Self;
    /// Bitwise in place NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    #[inline]
    fn not_assign(&mut self) {
        *self = self.clone().not();
    }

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

    // Reads the bit at i, panicing if the index is out of bounds
    #[must_use]
    fn read_bit(&self, i: u32) -> Bit;
    // Reads the bit at i, panicing if the index is out of bounds
    #[must_use]
    fn write_bit(&mut self, i: u32, bit: Bit);
}
