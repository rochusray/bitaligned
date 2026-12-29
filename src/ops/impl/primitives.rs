use crate::{
    Bit,
    ops::{
        BitIndex, Bitwise, BitwiseAssign, Sequencial, SequencialAssign, panic_index_out_of_bounds,
        sequencial::SequencialInfo,
    },
};

macro_rules! impl_integer {
    ($ty:ident, $uty:ident) => {
        impl Bitwise for $ty {
            #[inline(always)]
            fn new_zeros() -> Self {
                0
            }
            #[inline(always)]
            fn new_ones() -> Self {
                !0
            }
            #[inline(always)]
            fn new_splat_bit(bit: Bit) -> Self {
                Self::new_ones() * <Bit as Into<Self>>::into(bit)
            }

            #[inline(always)]
            fn and(self, other: &Self) -> Self {
                self & *other
            }
            #[inline(always)]
            fn or(self, other: &Self) -> Self {
                self | *other
            }
            #[inline(always)]
            fn xor(self, other: &Self) -> Self {
                self ^ *other
            }
            #[inline(always)]
            fn not(self) -> Self {
                !self
            }
        }
        impl BitwiseAssign for $ty {
            #[inline(always)]
            fn assign_zeros(&mut self) {
                *self = 0;
            }
            #[inline(always)]
            fn assign_ones(&mut self) {
                *self = !0;
            }
            #[inline(always)]
            fn assign_splat_bit(&mut self, bit: Bit) {
                *self *= <Bit as Into<Self>>::into(bit);
            }

            #[inline(always)]
            fn and_assign(&mut self, other: &Self) {
                *self &= *other;
            }
            #[inline(always)]
            fn andn_assign(&mut self, other: &Self) {
                *self &= !*other;
            }
            #[inline(always)]
            fn or_assign(&mut self, other: &Self) {
                *self |= *other;
            }
            #[inline(always)]
            fn orn_assign(&mut self, other: &Self) {
                *self |= !*other;
            }
            #[inline(always)]
            fn xor_assign(&mut self, other: &Self) {
                *self ^= *other;
            }
            #[inline(always)]
            fn not_assign(&mut self) {
                *self = !*self;
            }
            #[inline(always)]
            fn mux_assign(&mut self, other: &Self, select: &Self) {
                *self ^= ((*other ^ *self) & *select);
            }
        }
        impl SequencialInfo for $ty {
            #[inline(always)]
            fn bits(&self) -> u32 {
                size_of::<$ty>() as u32
            }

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
        }
        impl Sequencial for $ty {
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
        impl SequencialAssign for $ty {
            #[inline(always)]
            fn shift_left_assign(&mut self, n: u32) {
                *self = self.shift_left(n);
            }
            #[inline(always)]
            fn shift_right_assign(&mut self, n: u32) {
                *self = self.shift_right(n);
            }
            #[inline(always)]
            fn rotate_left_assign(&mut self, n: u32) {
                *self = self.rotate_left(n);
            }
            #[inline(always)]
            fn rotate_right_assign(&mut self, n: u32) {
                *self = self.rotate_right(n);
            }
            #[inline(always)]
            fn reverse_assign(&mut self) {
                *self = self.reverse();
            }
        }
        impl BitIndex for $ty {
            #[inline]
            fn read_bit(&self, index: u32) -> Bit {
                panic_index_out_of_bounds(index, $ty::BITS);
                Bit::new((*self >> index) as u8 & 1 != 0)
            }
            #[inline]
            fn write_bit(&mut self, index: u32, bit: Bit) {
                panic_index_out_of_bounds(index, $ty::BITS);
                self.mux_assign(&(<Bit as Into<$ty>>::into(bit) << index), &(1 << index));
            }
            #[inline]
            fn unset_bit(&mut self, index: u32) {
                panic_index_out_of_bounds(index, $ty::BITS);
                self.andn_assign(&(1 << index));
            }
            #[inline]
            fn set_bit(&mut self, index: u32) {
                panic_index_out_of_bounds(index, $ty::BITS);
                self.or_assign(&(1 << index));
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

impl Bitwise for bool {
    #[inline(always)]
    fn new_zeros() -> Self {
        false
    }
    #[inline(always)]
    fn new_ones() -> Self {
        true
    }
    #[inline(always)]
    fn new_splat_bit(bit: Bit) -> Self {
        bit.is_1()
    }

    #[inline(always)]
    fn and(self, other: &Self) -> Self {
        self & *other
    }
    #[inline(always)]
    fn or(self, other: &Self) -> Self {
        self | *other
    }
    #[inline(always)]
    fn xor(self, other: &Self) -> Self {
        self ^ *other
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn mux(mut self, other: &Self, select: &Self) -> Self {
        self.mux_assign(other, select);
        self
    }
}
impl BitwiseAssign for bool {
    #[inline(always)]
    fn assign_zeros(&mut self) {
        *self = false;
    }
    #[inline(always)]
    fn assign_ones(&mut self) {
        *self = true;
    }
    #[inline(always)]
    fn assign_splat_bit(&mut self, bit: Bit) {
        *self = bit.is_1();
    }

    #[inline(always)]
    fn and_assign(&mut self, other: &Self) {
        *self &= *other;
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: &Self) {
        *self &= !*other;
    }
    #[inline(always)]
    fn or_assign(&mut self, other: &Self) {
        *self |= *other;
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: &Self) {
        *self |= !*other;
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: &Self) {
        *self ^= *other;
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = !*self;
    }
    #[inline(always)]
    fn mux_assign(&mut self, other: &Self, select: &Self) {
        if *select {
            *self = *other;
        }
    }
}
impl SequencialInfo for bool {
    #[inline(always)]
    fn bits(&self) -> u32 {
        1
    }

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
}
impl Sequencial for bool {
    #[inline(always)]
    fn shift_left(self, n: u32) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn shift_right(self, n: u32) -> Self {
        (n == 0) & self
    }
    #[inline(always)]
    fn rotate_left(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
}
impl SequencialAssign for bool {
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
impl BitIndex for bool {
    #[inline]
    fn read_bit(&self, index: u32) -> Bit {
        panic_index_out_of_bounds(index, 1);
        Bit::new(*self)
    }
    #[inline]
    fn write_bit(&mut self, index: u32, bit: Bit) {
        panic_index_out_of_bounds(index, 1);
        *self = bit.is_1();
    }
}

impl Bitwise for Bit {
    #[inline(always)]
    fn new_zeros() -> Self {
        Self::ZERO
    }
    #[inline(always)]
    fn new_ones() -> Self {
        Self::ONE
    }
    #[inline(always)]
    fn new_splat_bit(bit: Bit) -> Self {
        bit
    }

    #[inline(always)]
    fn and(self, other: &Self) -> Self {
        self & *other
    }
    #[inline(always)]
    fn or(self, other: &Self) -> Self {
        self | *other
    }
    #[inline(always)]
    fn xor(self, other: &Self) -> Self {
        self ^ *other
    }
    #[inline(always)]
    fn not(self) -> Self {
        !self
    }
    #[inline(always)]
    fn mux(mut self, other: &Self, select: &Self) -> Self {
        self.mux_assign(other, select);
        self
    }
}
impl BitwiseAssign for Bit {
    #[inline(always)]
    fn assign_zeros(&mut self) {
        *self = Bit::ZERO;
    }
    #[inline(always)]
    fn assign_ones(&mut self) {
        *self = Bit::ONE;
    }
    #[inline(always)]
    fn assign_splat_bit(&mut self, bit: Bit) {
        *self = bit;
    }

    #[inline(always)]
    fn and_assign(&mut self, other: &Self) {
        *self &= *other;
    }
    #[inline(always)]
    fn andn_assign(&mut self, other: &Self) {
        *self &= !*other;
    }
    #[inline(always)]
    fn or_assign(&mut self, other: &Self) {
        *self |= *other;
    }
    #[inline(always)]
    fn orn_assign(&mut self, other: &Self) {
        *self |= !*other;
    }
    #[inline(always)]
    fn xor_assign(&mut self, other: &Self) {
        *self ^= *other;
    }
    #[inline(always)]
    fn not_assign(&mut self) {
        *self = !*self;
    }
    #[inline(always)]
    fn mux_assign(&mut self, other: &Self, select: &Self) {
        if select.is_1() {
            *self = *other;
        }
    }
}
impl SequencialInfo for Bit {
    #[inline(always)]
    fn bits(&self) -> u32 {
        1
    }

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
}
impl Sequencial for Bit {
    #[inline(always)]
    fn shift_left(self, n: u32) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn shift_right(self, n: u32) -> Self {
        Bit::new(n == 0) & self
    }
    #[inline(always)]
    fn rotate_left(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn rotate_right(self, _n: u32) -> Self {
        self
    }
    #[inline(always)]
    fn reverse(self) -> Self {
        self
    }
}
impl SequencialAssign for Bit {
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u32) {
        *self &= n == 0;
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn rotate_right_assign(&mut self, _n: u32) {}
    #[inline(always)]
    fn reverse_assign(&mut self) {}
}
impl BitIndex for Bit {
    #[inline]
    fn read_bit(&self, index: u32) -> Bit {
        panic_index_out_of_bounds(index, 1);
        *self
    }
    #[inline]
    fn write_bit(&mut self, index: u32, bit: Bit) {
        panic_index_out_of_bounds(index, 1);
        *self = bit;
    }
}
