use crate::{
    Bit,
    ops::{BitIndex, BitwiseAssign, SequencialAssign, sequencial::SequencialInfo},
    sized::BitSized,
};
use core::mem::zeroed;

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
    fn assign_zeros(&mut self) {
        let mut zero: T = unsafe { core::mem::MaybeUninit::uninit().assume_init() };
        zero.assign_zeros();
        self.fill(zero);
    }
    fn assign_ones(&mut self) {
        let mut one: T = unsafe { core::mem::MaybeUninit::uninit().assume_init() };
        one.assign_ones();
        self.fill(one);
    }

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
impl<T: BitIndex + BitSized + Copy> BitIndex for [T] {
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
