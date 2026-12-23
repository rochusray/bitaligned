use crate::{
    Bit,
    ops::{
        BitIndex, Bitwise, BitwiseAssign, Sequencial, SequencialAssign, panic_index_out_of_bounds,
        sequencial::SequencialInfo,
    },
    sized::BitSized,
};
use core::{array, mem::zeroed};

macro_rules! impl_integer {
    ($ty:ident, $uty:ident) => {
        impl Bitwise for $ty {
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

impl<const N: usize, T: Bitwise + Copy> Bitwise for [T; N] {
    #[inline]
    fn and(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].and(&other[i]))
    }
    #[inline]
    fn nand(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].nand(&other[i]))
    }
    #[inline]
    fn andn(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].andn(&other[i]))
    }
    #[inline]
    fn or(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].or(&other[i]))
    }
    #[inline]
    fn nor(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].nor(&other[i]))
    }
    #[inline]
    fn orn(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].orn(&other[i]))
    }
    #[inline]
    fn xor(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].xor(&other[i]))
    }
    #[inline]
    fn xnor(self, other: &Self) -> Self {
        array::from_fn(|i| self[i].xnor(&other[i]))
    }
    #[inline]
    fn not(self) -> Self {
        array::from_fn(|i| self[i].not())
    }
    #[inline]
    fn mux(self, other: &Self, select: &Self) -> Self {
        array::from_fn(|i| self[i].mux(&other[i], &select[i]))
    }
}
impl<const N: usize, T: BitwiseAssign + Copy> BitwiseAssign for [T; N] {
    #[inline]
    fn and_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].and_assign(&other[i]);
        }
    }
    #[inline]
    fn nand_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].nand_assign(&other[i]);
        }
    }
    #[inline]
    fn andn_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].andn_assign(&other[i]);
        }
    }
    #[inline]
    fn or_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].or_assign(&other[i]);
        }
    }
    #[inline]
    fn nor_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].nor_assign(&other[i]);
        }
    }
    #[inline]
    fn orn_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].orn_assign(&other[i]);
        }
    }
    #[inline]
    fn xor_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].xor_assign(&other[i]);
        }
    }
    #[inline]
    fn xnor_assign(&mut self, other: &Self) {
        for i in 0..N {
            self[i].xnor_assign(&other[i]);
        }
    }
    #[inline]
    fn not_assign(&mut self) {
        for i in 0..N {
            self[i].not_assign();
        }
    }
    #[inline]
    fn mux_assign(&mut self, other: &Self, select: &Self) {
        for i in 0..N {
            self[i].mux_assign(&other[i], &select[i]);
        }
    }
}
impl<const N: usize, T: SequencialInfo + BitSized + Copy> SequencialInfo for [T; N] {
    #[inline(always)]
    fn bits(&self) -> u32 {
        self[..].bits()
    }

    #[inline(always)]
    fn leading_zeros(&self) -> u32 {
        self[..].leading_zeros()
    }
    #[inline(always)]
    fn leading_ones(&self) -> u32 {
        self[..].leading_ones()
    }
    #[inline(always)]
    fn trailing_zeros(&self) -> u32 {
        self[..].trailing_zeros()
    }
    #[inline(always)]
    fn trailing_ones(&self) -> u32 {
        self[..].trailing_ones()
    }
    #[inline(always)]
    fn bit_width(&self) -> u32 {
        self[..].bit_width()
    }
    #[inline(always)]
    fn count_zeros(&self) -> u32 {
        self[..].count_zeros()
    }
    #[inline(always)]
    fn count_ones(&self) -> u32 {
        self[..].count_ones()
    }
}
impl<const N: usize, T: Sequencial + Bitwise + BitSized + Copy> Sequencial for [T; N] {}
impl<const N: usize, T: SequencialAssign + BitSized + Copy> SequencialAssign for [T; N] {
    #[inline(always)]
    fn shift_left_assign(&mut self, n: u32) {
        self[..].shift_left_assign(n);
    }
    #[inline(always)]
    fn shift_right_assign(&mut self, n: u32) {
        self[..].shift_right_assign(n);
    }
    #[inline(always)]
    fn rotate_left_assign(&mut self, n: u32) {
        self[..].rotate_left_assign(n);
    }
    #[inline(always)]
    fn rotate_right_assign(&mut self, n: u32) {
        self[..].rotate_right_assign(n);
    }
    #[inline(always)]
    fn reverse_assign(&mut self) {
        self[..].reverse_assign();
    }
}
impl<const N: usize, T: BitIndex + BitSized + Copy> BitIndex for [T; N] {
    #[inline]
    fn read_bit(&self, index: u32) -> Bit {
        T::read_bit(&self[(index / T::BITS) as usize], index % T::BITS)
    }
    #[inline]
    fn write_bit(&mut self, index: u32, bit: Bit) {
        T::write_bit(&mut self[(index / T::BITS) as usize], index % T::BITS, bit);
    }
    #[inline]
    fn set_bit(&mut self, index: u32) {
        T::set_bit(&mut self[(index / T::BITS) as usize], index % T::BITS);
    }
    #[inline]
    fn unset_bit(&mut self, index: u32) {
        T::unset_bit(&mut self[(index / T::BITS) as usize], index % T::BITS);
    }
}

/// Function to use slice::reverse instead of Sequencial::reverse, in generic implementation
#[inline(always)]
const fn reverse_array<T>(array: &mut [T]) {
    array.reverse();
}
/// Function to use slice::rotate_left instead of Sequencial::rotate_left, in generic implementation
#[inline(always)]
const fn rotate_array_left<T>(array: &mut [T], n: u32) {
    array.rotate_left(n as usize);
}
/// Function to use slice::rotate_right instead of Sequencial::rotate_right, in generic implementation
#[inline(always)]
const fn rotate_array_right<T>(array: &mut [T], n: u32) {
    array.rotate_right(n as usize);
}
impl<T: BitwiseAssign + Copy> BitwiseAssign for [T] {
    fn and_assign(&mut self, other: &Self) {
        let mut len: usize = self.len();
        if self.len() > other.len() {
            len = other.len();
            self[len..].fill(unsafe { zeroed() });
        }
        for i in 0..len {
            self[i].and_assign(&other[i]);
        }
    }
    fn nand_assign(&mut self, other: &Self) {
        let mut len: usize = self.len();
        if self.len() > other.len() {
            len = other.len();
            self[len..].fill({
                let mut tmp: T = unsafe { zeroed() };
                tmp.not_assign();
                tmp
            });
        }
        for i in 0..len {
            self[i].nand_assign(&other[i]);
        }
    }
    fn andn_assign(&mut self, other: &Self) {
        let len = self.len().min(other.len());
        for i in 0..len {
            self[i].andn_assign(&other[i]);
        }
    }
    fn or_assign(&mut self, other: &Self) {
        let len = self.len().min(other.len());
        for i in 0..len {
            self[i].or_assign(&other[i]);
        }
    }
    fn nor_assign(&mut self, other: &Self) {
        let mut len: usize = self.len();
        if self.len() > other.len() {
            for i in other.len()..len {
                self[i].not_assign();
            }
            len = other.len();
        }
        for i in 0..len {
            self[i].nor_assign(&other[i]);
        }
    }
    fn orn_assign(&mut self, other: &Self) {
        let mut len: usize = self.len();
        if self.len() > other.len() {
            len = other.len();
            self[len..].fill({
                let mut tmp: T = unsafe { zeroed() };
                tmp.not_assign();
                tmp
            });
        }
        for i in 0..len {
            self[i].orn_assign(&other[i]);
        }
    }
    fn xor_assign(&mut self, other: &Self) {
        let len = self.len().min(other.len());
        for i in 0..len {
            self[i].xor_assign(&other[i]);
        }
    }
    fn xnor_assign(&mut self, other: &Self) {
        let mut len: usize = self.len();
        if self.len() > other.len() {
            for i in other.len()..len {
                self[i].not_assign();
            }
            len = other.len();
        }
        for i in 0..len {
            self[i].xnor_assign(&other[i]);
        }
    }
    fn not_assign(&mut self) {
        for val in self {
            val.not_assign();
        }
    }
    fn mux_assign(&mut self, other: &Self, select: &Self) {
        let change_len = self.len().min(select.len());
        let mux_len = change_len.min(other.len());
        for i in 0..mux_len {
            self[i].mux_assign(&other[i], &select[i]);
        }
        for i in mux_len..change_len {
            self[i].andn_assign(&select[i]);
        }
    }
}
impl<T: SequencialInfo + BitSized + Copy> SequencialInfo for [T] {
    #[inline]
    fn bits(&self) -> u32 {
        let bits = self.len().strict_mul(T::BITS as usize);
        #[cfg(target_pointer_width = "64")]
        assert!(bits <= u32::MAX as usize);
        bits as u32
    }

    #[inline]
    fn leading_zeros(&self) -> u32 {
        let mut n = 0;
        for &val in self {
            let current = val.leading_zeros();
            n += current;
            if current < T::BITS {
                break;
            }
        }
        n
    }
    #[inline]
    fn leading_ones(&self) -> u32 {
        let mut n = 0;
        for &val in self {
            let current = val.leading_ones();
            n += current;
            if current < T::BITS {
                break;
            }
        }
        n
    }
    #[inline]
    fn trailing_zeros(&self) -> u32 {
        let mut n = 0;
        for &val in self.iter().rev() {
            let current = val.trailing_zeros();
            n += current;
            if current < T::BITS {
                break;
            }
        }
        n
    }
    #[inline]
    fn trailing_ones(&self) -> u32 {
        let mut n = 0;
        for &val in self.iter().rev() {
            let current = val.trailing_ones();
            n += current;
            if current < T::BITS {
                break;
            }
        }
        n
    }
    #[inline(always)]
    fn bit_width(&self) -> u32 {
        T::BITS - self.leading_zeros()
    }
    #[inline(always)]
    fn count_zeros(&self) -> u32 {
        // Count zeros uses count ones under the hood, so this is faster for arrays
        self.bits() - self.count_ones()
    }
    #[inline]
    fn count_ones(&self) -> u32 {
        let mut sum = 0;
        for val in self {
            sum += val.count_ones();
        }
        sum
    }
}
impl<T: SequencialAssign + BitSized + Copy> SequencialAssign for [T] {
    fn shift_left_assign(&mut self, mut n: u32) {
        if n >= T::BITS {
            self.fill(unsafe { zeroed() });
            return;
        }

        let array_shift = (n / T::BITS) as usize;
        if array_shift > 0 {
            self.copy_within(..(self.len() - array_shift), array_shift);
            self[..array_shift].fill(unsafe { zeroed() });
            n %= T::BITS;
        }
        if n > 0 {
            let inv_n = T::BITS - n;
            let mut i = self.len() - 1;
            loop {
                self[i].shift_left_assign(n);
                if i > array_shift {
                    self[i].or_assign(&{
                        let mut tmp = self[i - 1];
                        tmp.shift_right_assign(inv_n);
                        tmp
                    });
                    i -= 1;
                } else {
                    break;
                }
            }
        }
    }
    fn shift_right_assign(&mut self, mut n: u32) {
        if n >= T::BITS {
            self.fill(unsafe { zeroed() });
            return;
        }

        let array_shift = (n / T::BITS) as usize;
        if array_shift > 0 {
            self.copy_within(array_shift.., 0);
            let inv_array_shift = self.len() - array_shift;
            self[inv_array_shift..].fill(unsafe { zeroed() });
            n %= T::BITS;
        }
        if n > 0 {
            let inv_n = T::BITS - n;
            let mut i = 0;
            loop {
                self[i].shift_right_assign(n);
                if i < array_shift {
                    self[i].or_assign(&{
                        let mut tmp = self[i + 1];
                        tmp.shift_left_assign(inv_n);
                        tmp
                    });
                    i += 1;
                } else {
                    break;
                }
            }
        }
    }
    fn rotate_left_assign(&mut self, mut n: u32) {
        if n >= T::BITS {
            rotate_array_left(self, n / T::BITS);
            n %= T::BITS;
        }
        if n > 0 {
            if let Some(last) = self.last() {
                let inv_n = T::BITS - n;
                let mut last = *last;
                self.iter_mut().for_each(|val| {
                    last.shift_right_assign(inv_n);
                    let new = *val;
                    val.shift_left_assign(n);
                    val.or_assign(&last);
                    last = new;
                });
            }
        }
    }
    fn rotate_right_assign(&mut self, mut n: u32) {
        if n >= T::BITS {
            rotate_array_right(self, n / T::BITS);
            n %= T::BITS;
        }
        if n > 0 {
            if let Some(last) = self.first() {
                let inv_n = T::BITS - n;
                let mut last = *last;
                self.iter_mut().rev().for_each(|val| {
                    last.shift_left_assign(inv_n);
                    let new = *val;
                    val.shift_right_assign(n);
                    val.or_assign(&last);
                    last = new;
                });
            }
        }
    }
    #[inline]
    fn reverse_assign(&mut self) {
        self.iter_mut().for_each(|val| val.reverse_assign());
        reverse_array(self);
    }
}
