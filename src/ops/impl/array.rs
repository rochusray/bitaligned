use crate::{
    Bit,
    ops::{
        BitIndex, Bitwise, BitwiseAssign, Sequencial, SequencialAssign, sequencial::SequencialInfo,
    },
    sized::BitSized,
};
use core::array;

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
