use crate::Bit;

pub trait Owned: Sized + Clone {
    type BitIndex: From<u8> + Into<usize>;

    const BITS: Self::BitIndex;

    /// The amount of zeros, bevore the first one, counted from the most significant bit
    #[must_use]
    fn leading_zeros(&self) -> Self::BitIndex;
    /// The amount of ones, bevore the first zero, counted from the most significant bit
    #[must_use]
    fn leading_ones(&self) -> Self::BitIndex;
    /// The amount of zeros, bevore the first one, counted from the least significant bit
    #[must_use]
    fn trailing_zeros(&self) -> Self::BitIndex;
    /// The amount of ones, bevore the first zero, counted from the least significant bit
    #[must_use]
    fn trailing_ones(&self) -> Self::BitIndex;
    /// The amount of bits required, to store the value from the least significant bit
    #[must_use]
    fn bit_width(&self) -> Self::BitIndex;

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
    #[must_use]
    fn and_assign(&mut self, other: &Self);
    /// Bitwise NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    fn nand(self, other: &Self) -> Self;
    /// Bitwise in place NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    fn nand_assign(&mut self, other: &Self);
    /// Bitwise ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    fn andn(self, other: &Self) -> Self;
    /// Bitwise in place ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    #[must_use]
    fn andn_assign(&mut self, other: &Self);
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
    #[must_use]
    fn or_assign(&mut self, other: &Self);
    /// Bitwise NOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 0`
    #[must_use]
    fn nor(self, other: &Self) -> Self;
    /// Bitwise in place ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    fn nor_assign(&mut self, other: &Self);
    /// Bitwise ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    fn orn(self, other: &Self) -> Self;
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    #[must_use]
    fn orn_assign(&mut self, other: &Self);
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
    #[must_use]
    fn xor_assign(&mut self, other: &Self);
    /// Bitwise XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    fn xnor(self, other: &Self) -> Self;
    /// Bitwise in place XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    #[must_use]
    fn xnor_assign(&mut self, other: &Self);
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
    #[must_use]
    fn not_assign(&mut self);

    /// Shifts the bits to the left. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_left(self, n: Self::BitIndex) -> Self;
    /// Shifts the bits in place to the left. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_left_assign(&mut self, n: Self::BitIndex);
    /// Shifts the bits to the right. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_right(self, n: Self::BitIndex) -> Self;
    /// Shifts the bits in place to the right. If n is greater than len, this will result in a all zero slice
    #[must_use]
    fn shift_right_assign(&mut self, n: Self::BitIndex);
    /// Shifts the bits to the left, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_left(self, n: Self::BitIndex) -> Self;
    /// Shifts the bits in place to the left, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_left_assign(&mut self, n: Self::BitIndex);
    /// Shifts the bits to the right, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_right(self, n: Self::BitIndex) -> Self;
    /// Shifts the bits in place to the right, wrapping the shifted bits around to the right side.
    #[must_use]
    fn rotate_right_assign(&mut self, n: Self::BitIndex);
    /// Reverses the order of bits
    #[must_use]
    fn reverse(self) -> Self;
    /// Reverses the order of bits in place
    #[must_use]
    fn reverse_assign(&mut self);
}

macro_rules! impl_integer {
    ($ty:ident, $bits:expr, $uty:ident) => {
        impl Owned for $ty {
            type BitIndex = u8;

            const BITS: u8 = $bits;

            #[inline(always)]
            fn leading_zeros(&self) -> u8 {
                $ty::leading_zeros(*self) as u8
            }
            #[inline(always)]
            fn leading_ones(&self) -> u8 {
                $ty::leading_ones(*self) as u8
            }
            #[inline(always)]
            fn trailing_zeros(&self) -> u8 {
                $ty::trailing_zeros(*self) as u8
            }
            #[inline(always)]
            fn trailing_ones(&self) -> u8 {
                $ty::trailing_ones(*self) as u8
            }
            #[inline(always)]
            fn bit_width(&self) -> u8 {
                $uty::bit_width(*self as $uty) as u8
            }

            #[inline(always)]
            fn and(self, other: &Self) -> Self {
                self & *other
            }
            #[inline(always)]
            fn and_assign(&mut self, other: &Self) {
                *self &= *other;
            }
            #[inline(always)]
            fn nand(self, other: &Self) -> Self {
                !(self & *other)
            }
            #[inline(always)]
            fn nand_assign(&mut self, other: &Self) {
                *self &= *other;
                *self = !*self;
            }
            #[inline(always)]
            fn andn(self, other: &Self) -> Self {
                self & !*other
            }
            #[inline(always)]
            fn andn_assign(&mut self, other: &Self) {
                *self &= !*other;
            }
            #[inline(always)]
            fn or(self, other: &Self) -> Self {
                self | *other
            }
            #[inline(always)]
            fn or_assign(&mut self, other: &Self) {
                *self |= *other;
            }
            #[inline(always)]
            fn nor(self, other: &Self) -> Self {
                !(self | *other)
            }
            #[inline(always)]
            fn nor_assign(&mut self, other: &Self) {
                *self |= *other;
                *self = !*self;
            }
            #[inline(always)]
            fn orn(self, other: &Self) -> Self {
                self | !*other
            }
            #[inline(always)]
            fn orn_assign(&mut self, other: &Self) {
                *self |= !*other;
            }
            #[inline(always)]
            fn xor(self, other: &Self) -> Self {
                self ^ *other
            }
            #[inline(always)]
            fn xor_assign(&mut self, other: &Self) {
                *self ^= *other;
            }
            #[inline(always)]
            fn xnor(self, other: &Self) -> Self {
                !(self ^ *other)
            }
            #[inline(always)]
            fn xnor_assign(&mut self, other: &Self) {
                *self ^= !*other;
            }
            #[inline(always)]
            fn not(self) -> Self {
                !self
            }
            #[inline(always)]
            fn not_assign(&mut self) {
                *self = !*self;
            }

            #[inline(always)]
            fn shift_left(self, n: u8) -> Self {
                $ty::unbounded_shl(self, n as u32)
            }
            #[inline(always)]
            fn shift_left_assign(&mut self, n: u8) {
                *self = $ty::unbounded_shl(*self, n as u32);
            }
            #[inline(always)]
            fn shift_right(self, n: u8) -> Self {
                $ty::unbounded_shr(self, n as u32)
            }
            #[inline(always)]
            fn shift_right_assign(&mut self, n: u8) {
                *self = $ty::unbounded_shr(*self, n as u32);
            }
            #[inline(always)]
            fn rotate_left(self, n: u8) -> Self {
                $ty::rotate_left(self, n as u32)
            }
            #[inline(always)]
            fn rotate_left_assign(&mut self, n: u8) {
                *self = $ty::rotate_left(*self, n as u32);
            }
            #[inline(always)]
            fn rotate_right(self, n: u8) -> Self {
                $ty::rotate_right(self, n as u32)
            }
            #[inline(always)]
            fn rotate_right_assign(&mut self, n: u8) {
                *self = $ty::rotate_right(*self, n as u32);
            }
            #[inline(always)]
            fn reverse(self) -> Self {
                $ty::reverse_bits(self)
            }
            #[inline(always)]
            fn reverse_assign(&mut self) {
                *self = $ty::reverse_bits(*self);
            }
        }
    };
}
impl_integer!(i8, 8, u8);
impl_integer!(u8, 8, u8);
impl_integer!(i16, 16, u16);
impl_integer!(u16, 16, u16);
impl_integer!(i32, 32, u32);
impl_integer!(u32, 32, u32);
impl_integer!(i64, 64, u64);
impl_integer!(u64, 64, u64);
impl_integer!(i128, 128, u128);
impl_integer!(u128, 128, u128);
impl_integer!(isize, isize::BITS as u8, usize);
impl_integer!(usize, usize::BITS as u8, usize);

impl Owned for bool {
    type BitIndex = u8;

    const BITS: u8 = 1;

    #[inline(always)]
    fn leading_zeros(&self) -> u8 {
        (!*self) as u8
    }
    #[inline(always)]
    fn leading_ones(&self) -> u8 {
        *self as u8
    }
    #[inline(always)]
    fn trailing_zeros(&self) -> u8 {
        (!*self) as u8
    }
    #[inline(always)]
    fn trailing_ones(&self) -> u8 {
        *self as u8
    }
    #[inline(always)]
    fn bit_width(&self) -> u8 {
        *self as u8
    }

    #[inline(always)]
    fn and(self, other: &Self) -> Self {
        self & *other
    }
    #[inline(always)]
    fn and_assign(&mut self, other: &Self) {
        *self &= *other;
    }
    #[inline(always)]
    fn nand(self, other: &Self) -> Self {
        !(self & *other)
    }
    #[inline(always)]
    fn nand_assign(&mut self, other: &Self) {
        *self &= *other;
        *self = !*self;
    }
    #[inline(always)]
    fn andn(self, other: &Self) -> Self {
        self & !*other
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: &Self) {
        *self &= !*other;
    }
    #[inline(always)]
    fn or(self, other: &Self) -> Self {
        self | *other
    }
    #[inline(always)]
    fn or_assign(&mut self, other: &Self) {
        *self |= *other;
    }
    #[inline(always)]
    fn nor(self, other: &Self) -> Self {
        !(self | *other)
    }
    #[inline(always)]
    fn nor_assign(&mut self, other: &Self) {
        *self |= *other;
        *self = !*self;
    }
    #[inline(always)]
    fn orn(self, other: &Self) -> Self {
        self | !*other
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: &Self) {
        *self |= !*other;
    }
    #[inline(always)]
    fn xor(self, other: &Self) -> Self {
        self ^ *other
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: &Self) {
        *self ^= *other;
    }
    #[inline(always)]
    fn xnor(self, other: &Self) -> Self {
        !(self ^ *other)
    }
    #[inline(always)]
    fn xnor_assign(&mut self, other: &Self) {
        *self ^= !*other;
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = !*self;
    }

    #[inline(always)]
    fn shift_left(self, n: u8) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u8) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right(self, n: u8) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u8) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left(self, _n: u8) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u8) {}
    #[inline(always)]
    fn rotate_right(self, _n: u8) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u8) {}
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
impl Owned for Bit {
    type BitIndex = u8;

    const BITS: u8 = 1;

    #[inline(always)]
    fn leading_zeros(&self) -> u8 {
        self.is_0() as u8
    }
    #[inline(always)]
    fn leading_ones(&self) -> u8 {
        self.is_1() as u8
    }
    #[inline(always)]
    fn trailing_zeros(&self) -> u8 {
        self.is_0() as u8
    }
    #[inline(always)]
    fn trailing_ones(&self) -> u8 {
        self.is_1() as u8
    }
    #[inline(always)]
    fn bit_width(&self) -> u8 {
        self.is_1() as u8
    }

    #[inline(always)]
    fn and(self, other: &Self) -> Self {
        self & *other
    }
    #[inline(always)]
    fn and_assign(&mut self, other: &Self) {
        *self &= *other;
    }
    #[inline(always)]
    fn nand(self, other: &Self) -> Self {
        !(self & *other)
    }
    #[inline(always)]
    fn nand_assign(&mut self, other: &Self) {
        *self &= *other;
        *self = !*self;
    }
    #[inline(always)]
    fn andn(self, other: &Self) -> Self {
        self & !*other
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: &Self) {
        *self &= !*other;
    }
    #[inline(always)]
    fn or(self, other: &Self) -> Self {
        self | *other
    }
    #[inline(always)]
    fn or_assign(&mut self, other: &Self) {
        *self |= *other;
    }
    #[inline(always)]
    fn nor(self, other: &Self) -> Self {
        !(self | *other)
    }
    #[inline(always)]
    fn nor_assign(&mut self, other: &Self) {
        *self |= *other;
        *self = !*self;
    }
    #[inline(always)]
    fn orn(self, other: &Self) -> Self {
        self | !*other
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: &Self) {
        *self |= !*other;
    }
    #[inline(always)]
    fn xor(self, other: &Self) -> Self {
        self ^ *other
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: &Self) {
        *self ^= *other;
    }
    #[inline(always)]
    fn xnor(self, other: &Self) -> Self {
        !(self ^ *other)
    }
    #[inline(always)]
    fn xnor_assign(&mut self, other: &Self) {
        *self ^= !*other;
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = !*self;
    }

    #[inline(always)]
    fn shift_left(self, n: u8) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u8) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right(self, n: u8) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u8) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left(self, _n: u8) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u8) {}
    #[inline(always)]
    fn rotate_right(self, _n: u8) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u8) {}
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
