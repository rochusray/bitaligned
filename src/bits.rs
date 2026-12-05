use crate::Bit;

pub trait Bits: Sized + Clone + Copy {
    /// The amount of bits in this slice
    fn len(self) -> u16;
    #[inline(always)]
    fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The amount of zeros, bevore the first one, counted from the most significant bit
    fn leading_zeros(self) -> u16;
    /// The amount of ones, bevore the first zero, counted from the most significant bit
    fn leading_ones(self) -> u16;
    /// The amount of zeros, bevore the first one, counted from the least significant bit
    fn trailing_zeros(self) -> u16;
    /// The amount of ones, bevore the first zero, counted from the least significant bit
    fn trailing_ones(self) -> u16;
    /// The amount of bits required, to store the value from the least significant bit
    fn bit_width(self) -> u16;

    /// Bitwise AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    fn and(self, other: Self) -> Self;
    /// Bitwise NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn nand(self, other: Self) -> Self;
    /// Bitwise ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn andn(self, other: Self) -> Self;
    /// Bitwise OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn or(self, other: Self) -> Self;
    /// Bitwise NOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 0`
    fn nor(self, other: Self) -> Self;
    /// Bitwise ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn orn(self, other: Self) -> Self;
    /// Bitwise XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn xor(self, other: Self) -> Self;
    /// Bitwise XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    fn xnor(self, other: Self) -> Self;
    /// Bitwise NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    fn not(self) -> Self;

    /// Shifts the bits to the left. If n is greater than len, this will result in a all zero slice
    fn shift_left(self, n: u16) -> Self;
    /// Shifts the bits to the right. If n is greater than len, this will result in a all zero slice
    fn shift_right(self, n: u16) -> Self;
    /// Shifts the bits to the left, wrapping the shifted bits around to the right side.
    fn rotate_left(self, n: u16) -> Self;
    /// Shifts the bits to the right, wrapping the shifted bits around to the right side.
    fn rotate_right(self, n: u16) -> Self;
    /// Reverses the order of bits
    fn reverse(self) -> Self;
}
pub trait MutBits: Bits {
    /// Bitwise in place AND operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    fn and_assign(&mut self, other: Self);
    /// Bitwise in place NAND operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn nand_assign(&mut self, other: Self);
    /// Bitwise in place ANDN operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn andn_assign(&mut self, other: Self);
    /// Bitwise in place OR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn or_assign(&mut self, other: Self);
    /// Bitwise in place ORN operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn nor_assign(&mut self, other: Self);
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 1`
    fn orn_assign(&mut self, other: Self);
    /// Bitwise in place XOR operation
    /// Truth table:
    /// - `0, 0 -> 0`
    /// - `0, 1 -> 1`
    /// - `1, 0 -> 1`
    /// - `1, 1 -> 0`
    fn xor_assign(&mut self, other: Self);
    /// Bitwise in place XNOR operation
    /// Truth table:
    /// - `0, 0 -> 1`
    /// - `0, 1 -> 0`
    /// - `1, 0 -> 0`
    /// - `1, 1 -> 1`
    fn xnor_assign(&mut self, other: Self);
    /// Bitwise in place NOT operation
    /// Truth table:
    /// - `0 -> 1`
    /// - `1 -> 0`
    fn not_assign(&mut self);

    /// Shifts the bits in place to the left. If n is greater than len, this will result in a all zero slice
    fn shift_left_assign(&mut self, n: u16);
    /// Shifts the bits in place to the right. If n is greater than len, this will result in a all zero slice
    fn shift_right_assign(&mut self, n: u16);
    /// Shifts the bits in place to the left, wrapping the shifted bits around to the right side.
    fn rotate_left_assign(&mut self, n: u16);
    /// Shifts the bits in place to the right, wrapping the shifted bits around to the right side.
    fn rotate_right_assign(&mut self, n: u16);
    /// Reverses the order of bits in place
    fn reverse_assign(&mut self);
}

macro_rules! impl_int {
    ($ty:ty as $as_ty:ty) => {
        impl Bits for $ty {
            #[inline(always)]
            fn len(self) -> u16 {
                size_of::<$ty>() as u16 * 8
            }
            #[inline(always)]
            fn is_empty(self) -> bool {
                false
            }

            #[inline(always)]
            fn leading_zeros(self) -> u16 {
                self.leading_zeros() as u16
            }
            #[inline(always)]
            fn leading_ones(self) -> u16 {
                self.leading_ones() as u16
            }
            #[inline(always)]
            fn trailing_zeros(self) -> u16 {
                self.trailing_zeros() as u16
            }
            #[inline(always)]
            fn trailing_ones(self) -> u16 {
                self.trailing_ones() as u16
            }
            #[inline(always)]
            fn bit_width(self) -> u16 {
                (self as $as_ty).bit_width() as u16
            }

            #[inline(always)]
            fn and(self, other: $ty) -> $ty {
                self & other
            }
            #[inline(always)]
            fn nand(self, other: $ty) -> $ty {
                !(self & other)
            }
            #[inline(always)]
            fn andn(self, other: $ty) -> $ty {
                self & !other
            }
            #[inline(always)]
            fn or(self, other: $ty) -> $ty {
                self | other
            }
            #[inline(always)]
            fn nor(self, other: $ty) -> $ty {
                !(self | other)
            }
            #[inline(always)]
            fn orn(self, other: $ty) -> $ty {
                self | !other
            }
            #[inline(always)]
            fn xor(self, other: $ty) -> $ty {
                self ^ other
            }
            #[inline(always)]
            fn xnor(self, other: $ty) -> $ty {
                !(self ^ other)
            }
            #[inline(always)]
            fn not(self) -> $ty {
                !self
            }
            #[inline(always)]
            fn shift_left(self, n: u16) -> $ty {
                self.unbounded_shl(n.into())
            }
            #[inline(always)]
            fn shift_right(self, n: u16) -> $ty {
                self.unbounded_shr(n.into())
            }
            #[inline(always)]
            fn rotate_left(self, n: u16) -> $ty {
                self.rotate_left(n.into())
            }
            #[inline(always)]
            fn rotate_right(self, n: u16) -> $ty {
                self.rotate_right(n.into())
            }
            #[inline(always)]
            fn reverse(self) -> $ty {
                self.reverse_bits()
            }
        }

        impl MutBits for $ty {
            #[inline(always)]
            fn and_assign(&mut self, other: $ty) {
                *self &= other;
            }
            #[inline(always)]
            fn nand_assign(&mut self, other: $ty) {
                *self &= other;
                *self = !*self;
            }
            #[inline(always)]
            fn andn_assign(&mut self, other: $ty) {
                *self &= !other;
            }
            #[inline(always)]
            fn or_assign(&mut self, other: $ty) {
                *self |= other;
            }
            #[inline(always)]
            fn nor_assign(&mut self, other: $ty) {
                *self |= other;
                *self = !*self;
            }
            #[inline(always)]
            fn orn_assign(&mut self, other: $ty) {
                *self |= !other;
            }
            #[inline(always)]
            fn xor_assign(&mut self, other: $ty) {
                *self ^= other;
            }
            #[inline(always)]
            fn xnor_assign(&mut self, other: $ty) {
                *self ^= !other;
            }
            #[inline(always)]
            fn not_assign(&mut self) {
                *self = !*self;
            }

            #[inline(always)]
            fn shift_left_assign(&mut self, n: u16) {
                *self = Bits::shift_left(*self, n)
            }
            #[inline(always)]
            fn shift_right_assign(&mut self, n: u16) {
                *self = Bits::shift_right(*self, n)
            }
            #[inline(always)]
            fn rotate_left_assign(&mut self, n: u16) {
                *self = Bits::rotate_left(*self, n);
            }
            #[inline(always)]
            fn rotate_right_assign(&mut self, n: u16) {
                *self = Bits::rotate_right(*self, n);
            }
            #[inline(always)]
            fn reverse_assign(&mut self) {
                *self = Bits::reverse(*self);
            }
        }
    };
}
impl_int!(i8 as u8);
impl_int!(u8 as u8);
impl_int!(i16 as u16);
impl_int!(u16 as u16);
impl_int!(i32 as u32);
impl_int!(u32 as u32);
impl_int!(i64 as u64);
impl_int!(u64 as u64);
impl_int!(i128 as u128);
impl_int!(u128 as u128);
impl_int!(isize as usize);
impl_int!(usize as usize);
impl Bits for bool {
    #[inline(always)]
    fn len(self) -> u16 {
        1
    }
    #[inline(always)]
    fn leading_zeros(self) -> u16 {
        (!self) as u16
    }
    #[inline(always)]
    fn leading_ones(self) -> u16 {
        self as u16
    }
    #[inline(always)]
    fn trailing_zeros(self) -> u16 {
        self.leading_zeros()
    }
    #[inline(always)]
    fn trailing_ones(self) -> u16 {
        self.leading_ones()
    }
    #[inline(always)]
    fn bit_width(self) -> u16 {
        self as u16
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        self && other
    }
    #[inline(always)]
    fn nand(self, other: Self) -> Self {
        !(self && other)
    }
    #[inline(always)]
    fn andn(self, other: Self) -> Self {
        self && !other
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        self || other
    }
    #[inline(always)]
    fn nor(self, other: Self) -> Self {
        !(self || other)
    }
    #[inline(always)]
    fn orn(self, other: Self) -> Self {
        self || !other
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        self != other
    }
    #[inline(always)]
    fn xnor(self, other: Self) -> Self {
        self == other
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn shift_left(self, n: u16) -> Self {
        n == 0 && self
    }
    #[inline(always)]
    fn shift_right(self, n: u16) -> Self {
        self.shift_left(n)
    }
    #[inline(always)]
    fn rotate_left(self, _n: u16) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right(self, _n: u16) -> Self {
        self
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
}
impl MutBits for bool {
    #[inline(always)]
    fn and_assign(&mut self, other: Self) {
        *self = self.and(other);
    }
    #[inline(always)]
    fn nand_assign(&mut self, other: Self) {
        *self = self.nand(other);
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: Self) {
        *self = self.andn(other);
    }
    #[inline(always)]
    fn or_assign(&mut self, other: Self) {
        *self = self.or(other);
    }
    #[inline(always)]
    fn nor_assign(&mut self, other: Self) {
        *self = self.nor(other);
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: Self) {
        *self = self.orn(other);
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: Self) {
        *self = self.xor(other);
    }
    #[inline(always)]
    fn xnor_assign(&mut self, other: Self) {
        *self = self.xnor(other);
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = self.not();
    }

    #[inline(always)]
    fn shift_left_assign(&mut self, n: u16) {
        *self = self.shift_left(n);
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u16) {
        *self = self.shift_right(n);
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u16) {}
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u16) {}
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
impl Bits for Bit {
    #[inline(always)]
    fn len(self) -> u16 {
        1
    }
    #[inline(always)]
    fn leading_zeros(self) -> u16 {
        self.is_0() as u16
    }
    #[inline(always)]
    fn leading_ones(self) -> u16 {
        self.is_1() as u16
    }
    #[inline(always)]
    fn trailing_zeros(self) -> u16 {
        self.leading_zeros()
    }
    #[inline(always)]
    fn trailing_ones(self) -> u16 {
        self.leading_ones()
    }
    #[inline(always)]
    fn bit_width(self) -> u16 {
        self.is_1() as u16
    }
    #[inline(always)]
    fn and(self, other: Self) -> Self {
        self & other
    }
    #[inline(always)]
    fn nand(self, other: Self) -> Self {
        !(self & other)
    }
    #[inline(always)]
    fn andn(self, other: Self) -> Self {
        self & !other
    }
    #[inline(always)]
    fn or(self, other: Self) -> Self {
        self | other
    }
    #[inline(always)]
    fn nor(self, other: Self) -> Self {
        !(self | other)
    }
    #[inline(always)]
    fn orn(self, other: Self) -> Self {
        self | !other
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        self ^ other
    }
    #[inline(always)]
    fn xnor(self, other: Self) -> Self {
        self ^ !other
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn shift_left(self, n: u16) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_right(self, n: u16) -> Self {
        self.shift_left(n)
    }
    #[inline(always)]
    fn rotate_left(self, _n: u16) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right(self, _n: u16) -> Self {
        self
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
}
impl MutBits for Bit {
    #[inline(always)]
    fn and_assign(&mut self, other: Self) {
        *self = self.and(other);
    }
    #[inline(always)]
    fn nand_assign(&mut self, other: Self) {
        *self = self.nand(other);
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: Self) {
        *self = self.andn(other);
    }
    #[inline(always)]
    fn or_assign(&mut self, other: Self) {
        *self = self.or(other);
    }
    #[inline(always)]
    fn nor_assign(&mut self, other: Self) {
        *self = self.nor(other);
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: Self) {
        *self = self.orn(other);
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: Self) {
        *self = self.xor(other);
    }
    #[inline(always)]
    fn xnor_assign(&mut self, other: Self) {
        *self = self.xnor(other);
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = self.not();
    }

    #[inline(always)]
    fn shift_left_assign(&mut self, n: u16) {
        *self = self.shift_left(n);
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u16) {
        *self = self.shift_right(n);
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u16) {}
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u16) {}
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
