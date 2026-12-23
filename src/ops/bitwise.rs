pub trait Bitwise: Sized + BitwiseAssign {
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
    #[inline]
    fn nand(self, other: &Self) -> Self {
        self.and(other).not()
    }
    /// Bitwise ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    #[inline]
    fn andn(self, other: &Self) -> Self
    where
        Self: Copy,
    {
        self.and(&other.not())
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
    #[inline]
    fn nor(self, other: &Self) -> Self {
        self.or(other).not()
    }
    /// Bitwise ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    #[inline]
    fn orn(self, other: &Self) -> Self
    where
        Self: Copy,
    {
        self.or(&other.not())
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
    #[inline]
    fn xnor(self, other: &Self) -> Self {
        self.xor(other).not()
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
    fn mux(self, other: &Self, select: &Self) -> Self
    where
        Self: Copy,
    {
        self.xor(&self.xor(other).and(select))
    }
}
pub trait BitwiseAssign {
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
    fn andn_assign(&mut self, other: &Self)
    where
        Self: Copy,
    {
        let mut other = *other;
        other.not_assign();
        self.and_assign(&other);
    }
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
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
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
    #[inline]
    fn orn_assign(&mut self, other: &Self)
    where
        Self: Copy,
    {
        let mut other = *other;
        other.not_assign();
        self.or_assign(&other);
    }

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
    fn mux_assign(&mut self, other: &Self, select: &Self)
    where
        Self: Copy,
    {
        let mut other = *other;
        other.xor_assign(self);
        other.and_assign(select);
        self.xor_assign(&other);
    }
}
