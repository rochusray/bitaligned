use crate::Bit;

pub trait Bitwise: Sized + BitwiseAssign {
    /// Returns a new instance of Self, with all bits set to zero
    /// Example:
    /// ```
    /// use bitaligned::ops::Bitwise;
    ///
    /// let zero = u8::new_zeros();
    /// assert_eq!(zero, 0b00000000);
    /// ```
    #[must_use]
    #[inline(always)]
    fn new_zeros() -> Self {
        unsafe { core::mem::zeroed() }
    }
    /// Returns a new instance of Self, with all bits set to one
    /// Example:
    /// ```
    /// use bitaligned::ops::Bitwise;
    ///
    /// let one = u8::new_ones();
    /// assert_eq!(one, 0b11111111);
    /// ```
    #[must_use]
    #[inline(always)]
    fn new_ones() -> Self {
        Self::new_zeros().not()
    }
    /// Returns a new instance of Self, with all bits set to the value of bit
    /// Example:
    /// ```
    /// use bitaligned::{Bit, ops::Bitwise};
    ///
    /// let zero = u8::new_splat_bit(Bit::ZERO);
    /// let one = u8::new_splat_bit(Bit::ONE);
    /// assert_eq!(zero, 0b00000000);
    /// assert_eq!(one, 0b11111111);
    /// ```
    #[must_use]
    #[inline]
    fn new_splat_bit(bit: Bit) -> Self {
        let mut result = Self::new_zeros();
        if bit.is_1() {
            result.not_assign();
        }
        result
    }

    /// Bitwise AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline(always)]
    fn and(mut self, other: &Self) -> Self {
        self.and_assign(other);
        self
    }
    /// Bitwise NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline(always)]
    fn nand(mut self, other: &Self) -> Self {
        self.nand_assign(other);
        self
    }
    /// Bitwise ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline(always)]
    fn andn(mut self, other: &Self) -> Self {
        self.andn_assign(other);
        self
    }

    /// Bitwise OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline(always)]
    fn or(mut self, other: &Self) -> Self {
        self.or_assign(other);
        self
    }
    /// Bitwise NOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline(always)]
    fn nor(mut self, other: &Self) -> Self {
        self.nor_assign(other);
        self
    }
    /// Bitwise ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline(always)]
    fn orn(mut self, other: &Self) -> Self {
        self.orn_assign(other);
        self
    }
    /// Bitwise XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline(always)]
    fn xor(mut self, other: &Self) -> Self {
        self.xor_assign(other);
        self
    }
    /// Bitwise XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline(always)]
    fn xnor(mut self, other: &Self) -> Self {
        self.xnor_assign(other);
        self
    }
    /// Bitwise NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    #[must_use]
    #[inline(always)]
    fn not(mut self) -> Self {
        self.not_assign();
        self
    }

    /// Bitwise multiplexer operation
    /// For every bit (n), it will return selfₙ if selectₙ is 0, or otherₙ if selectₙ is 1
    /// This is equivalent to (self & !select) | (other & select)
    #[must_use]
    #[inline(always)]
    fn mux(mut self, other: &Self, select: &Self) -> Self {
        self.mux_assign(other, select);
        self
    }
}
pub trait BitwiseAssign {
    /// Sets all bits in self to zero
    fn assign_zeros(&mut self);
    /// Sets all bits in self to one
    #[inline(always)]
    fn assign_ones(&mut self) {
        self.assign_zeros();
        self.not_assign();
    }
    /// Sets all bits in self to the value of bit
    #[inline(always)]
    fn assign_splat_bit(&mut self, bit: Bit) {
        self.assign_zeros();
        if bit.is_1() {
            self.assign_ones();
        }
    }

    /// Bitwise in place AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    fn and_assign(&mut self, other: &Self);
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
    /// Bitwise in place ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn andn_assign(&mut self, other: &Self);
    /// Bitwise in place OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn or_assign(&mut self, other: &Self);
    /// Bitwise in place ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 0`
    #[inline]
    fn nor_assign(&mut self, other: &Self) {
        self.or_assign(other);
        self.not_assign();
    }
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn orn_assign(&mut self, other: &Self);

    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn xor_assign(&mut self, other: &Self);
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

    /// Bitwise in place NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    fn not_assign(&mut self);

    /// Bitwise in place multiplexer operation
    /// For every bit (n), it will set selfₙ to otherₙ if selectₙ is 1
    /// This is equivalent to self = (self & !select) | (other & select);
    // self ^ ((other ^ self) & select)
    fn mux_assign(&mut self, other: &Self, select: &Self);
}
