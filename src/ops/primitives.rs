use crate::{Bit, ops::BitOps};

macro_rules! impl_integer {
    ($ty:ident, $uty:ident) => {
        impl BitOps for $ty {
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

            #[inline]
            fn read_bit(&self, i: u32) -> Bit {
                if i >= $ty::BITS {
                    crate::ops::panic_index_out_of_bounds();
                } else {
                    Bit::new((unsafe { $ty::unchecked_shr(*self, i) } as u8 & 1) == 1)
                }
            }
            #[inline]
            fn write_bit(&mut self, i: u32, bit: Bit) {
                if i >= $ty::BITS {
                    crate::ops::panic_index_out_of_bounds();
                } else {
                    let mask = unsafe { $ty::unchecked_shl(1, i) };
                    if bit.is_1() {
                        self.or_assign(&mask);
                    } else {
                        self.andn_assign(&mask);
                    }
                }
            }
        }
    };
}
impl_integer!(i8, u8);
impl_integer!(u8, u8);
impl_integer!(i16, u16);
impl_integer!(u16, u16);
impl_integer!(i32, u32);
impl_integer!(u32, u32);
impl_integer!(i64, u64);
impl_integer!(u64, u64);
impl_integer!(i128, u128);
impl_integer!(u128, u128);
impl_integer!(isize, usize);
impl_integer!(usize, usize);

impl BitOps for bool {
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

    #[inline(always)]
    fn read_bit(&self, i: u32) -> Bit {
        if i > 0 {
            crate::ops::panic_index_out_of_bounds();
        } else {
            Bit::new(*self)
        }
    }
    #[inline(always)]
    fn write_bit(&mut self, i: u32, bit: Bit) {
        if i > 0 {
            crate::ops::panic_index_out_of_bounds();
        } else {
            *self = bit.is_1();
        }
    }
}
impl BitOps for Bit {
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

    #[inline(always)]
    fn read_bit(&self, i: u32) -> Bit {
        if i > 0 {
            crate::ops::panic_index_out_of_bounds();
        } else {
            *self
        }
    }
    #[inline(always)]
    fn write_bit(&mut self, i: u32, bit: Bit) {
        if i > 0 {
            crate::ops::panic_index_out_of_bounds();
        } else {
            *self = bit;
        }
    }
}
