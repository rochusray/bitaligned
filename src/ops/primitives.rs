use crate::{Bit, ops::BitOps};

macro_rules! impl_integer {
    ($ty:ident, $bits:expr, $uty:ident) => {
        impl BitOps for $ty {
            const BITS: u32 = $bits;

            #[inline(always)]
            fn leading_zeros(&self) -> u32 {
                $ty::leading_zeros(*self)
            }
            #[inline(always)]
            fn leading_ones(&self) -> u32 {
                $ty::leading_ones(*self)
            }
            #[inline(always)]
            fn trailing_zeros(&self) -> u32 {
                $ty::trailing_zeros(*self)
            }
            #[inline(always)]
            fn trailing_ones(&self) -> u32 {
                $ty::trailing_ones(*self)
            }
            #[inline(always)]
            fn bit_width(&self) -> u32 {
                $uty::bit_width(*self as $uty)
            }
            #[inline(always)]
            fn count_zeros(&self) -> u32 {
                $ty::count_zeros(*self)
            }
            #[inline(always)]
            fn count_ones(&self) -> u32 {
                $ty::count_ones(*self)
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
                self ^ !*other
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
            fn shift_left(self, n: u32) -> Self {
                $ty::unbounded_shl(self, n)
            }
            #[inline(always)]
            fn shift_right(self, n: u32) -> Self {
                $ty::unbounded_shr(self, n)
            }
            #[inline(always)]
            fn rotate_left(self, n: u32) -> Self {
                $ty::rotate_left(self, n)
            }
            #[inline(always)]
            fn rotate_right(self, n: u32) -> Self {
                $ty::rotate_right(self, n)
            }
            #[inline(always)]
            fn reverse(self) -> Self {
                $ty::reverse_bits(self)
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
impl_integer!(isize, isize::BITS as u32, usize);
impl_integer!(usize, usize::BITS as u32, usize);

impl BitOps for bool {
    const BITS: u32 = 1;

    #[inline(always)]
    fn leading_zeros(&self) -> u32 {
        self.count_zeros()
    }
    #[inline(always)]
    fn leading_ones(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn trailing_zeros(&self) -> u32 {
        self.count_zeros()
    }
    #[inline(always)]
    fn trailing_ones(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn bit_width(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn count_zeros(&self) -> u32 {
        !(*self) as u32
    }
    #[inline(always)]
    fn count_ones(&self) -> u32 {
        *self as u32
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
    fn shift_left(self, n: u32) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right(self, n: u32) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn rotate_right(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
impl BitOps for Bit {
    const BITS: u32 = 1;

    #[inline(always)]
    fn leading_zeros(&self) -> u32 {
        self.count_zeros()
    }
    #[inline(always)]
    fn leading_ones(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn trailing_zeros(&self) -> u32 {
        self.count_zeros()
    }
    #[inline(always)]
    fn trailing_ones(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn bit_width(&self) -> u32 {
        self.count_ones()
    }
    #[inline(always)]
    fn count_zeros(&self) -> u32 {
        self.is_0() as u32
    }
    #[inline(always)]
    fn count_ones(&self) -> u32 {
        self.is_1() as u32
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
    fn shift_left(self, n: u32) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right(self, n: u32) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn rotate_right(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
