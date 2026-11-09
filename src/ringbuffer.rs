use core::mem::MaybeUninit;

use anysize::{BitsU8, BitsU16, BitsU32, BitsUSize};
use zerocopy::{FromBytes, Immutable, IntoBytes};

use crate::utils::rotate_bits_left;

pub trait BitRingBuffer: Default {
    type Buffer: FromBytes + IntoBytes;

    #[must_use]
    fn can_write(&self, n: BitsU16) -> bool {
        self.len_write() >= n
    }
    #[must_use]
    fn can_read(&self, n: BitsU16) -> bool {
        self.len_read() >= n
    }

    #[must_use]
    fn len_write(&self) -> BitsU16;
    #[must_use]
    fn len_read(&self) -> BitsU16;

    fn from_buffer(buffer: Self::Buffer) -> Self;

    fn push<T: FromBytes + IntoBytes + Immutable>(&mut self, item: &T, n: BitsU16) -> Option<()> {
        if n == BitsU16::ZERO {
            return Some(());
        }

        self.can_write(n).then(|| unsafe {
            self.push_unchecked(item, n);
        })
    }
    unsafe fn push_unchecked<T: FromBytes + IntoBytes + Immutable>(&mut self, item: &T, n: BitsU16);

    /// Pushes bits on the buffer. If the buffer is full, it will pull-align the buffer, run f on it, return the result of f and push the remaining bits.
    fn push_then<I: FromBytes + IntoBytes + Immutable, O>(
        &mut self,
        item: &I,
        n: BitsU16,
        callback: fn(Self::Buffer) -> O,
    ) -> Option<O> {
        if n == BitsU16::ZERO || n > BitsU16::of::<Self::Buffer>() {
            return None;
        }

        let len = self.len_write();
        if len > n {
            unsafe {
                self.push_unchecked(item, n);
            }
            None
        } else {
            if len != BitsU16::ZERO {
                unsafe {
                    self.push_unchecked(item, len);
                }
            }
            let result = callback(unsafe { core::mem::take(self).into_buffer_unchecked() });
            if len < n {
                unsafe {
                    self.push_unchecked(item, n - len);
                }
            }
            Some(result)
        }
    }
    /// Pulls bits from the buffer. If the buffer is empty, it will replace itself with buffer, continue pulling, run f on the pulled item and return the result
    fn pull_then<I, O: FromBytes + IntoBytes + Immutable>(
        &mut self,
        input: I,
        n: BitsU16,
        callback: fn(I) -> Self::Buffer,
    ) -> Option<O> {
        if n == BitsU16::ZERO || n > BitsU16::of::<Self::Buffer>() {
            return None;
        }

        let len = self.len_read();
        if len > n {
            Some(unsafe { self.pull_unchecked(n) })
        } else {
            let mut result: O = if len != BitsU16::ZERO {
                unsafe { self.pull_unchecked(len) }
            } else {
                O::new_zeroed()
            };

            *self = Self::from_buffer(callback(input));

            if len < n {
                let mut new_bits: O = unsafe { self.pull_unchecked(n - len) };
                rotate_bits_left(
                    new_bits.as_mut_bytes(),
                    BitsU32::new(*len.as_u32() & ((1 << 3) - 1)),
                );
                new_bits.as_mut_bytes().rotate_left((*len.as_usize()) >> 3);

                for i in *len..*n {
                    result.as_mut_bytes()[i as usize] = new_bits.as_bytes()[i as usize];
                }
            }

            Some(result)
        }
    }

    #[must_use]
    fn pull<T: FromBytes + IntoBytes + Immutable>(&mut self, n: BitsU16) -> Option<T> {
        if n == BitsU16::ZERO {
            return Some(T::new_zeroed());
        }

        self.peek(n).inspect(|_| unsafe {
            self.step_unchecked(n);
        })
    }
    #[must_use]
    unsafe fn pull_unchecked<T: FromBytes + IntoBytes + Immutable>(&mut self, n: BitsU16) -> T {
        unsafe {
            let result = self.peek_unchecked(n);
            self.step_unchecked(n);
            result
        }
    }
    #[must_use]
    fn peek<T: FromBytes + IntoBytes + Immutable>(&mut self, n: BitsU16) -> Option<T> {
        if n == BitsU16::ZERO {
            return Some(T::new_zeroed());
        }

        self.can_read(n).then(|| unsafe { self.peek_unchecked(n) })
    }
    #[must_use]
    unsafe fn peek_unchecked<T: FromBytes + IntoBytes + Immutable>(&mut self, n: BitsU16) -> T;

    #[must_use]
    unsafe fn into_buffer_unchecked(self) -> Self::Buffer;

    fn step(&mut self, n: BitsU16) -> Option<()> {
        self.can_read(n).then(|| unsafe {
            self.step_unchecked(n);
        })
    }
    unsafe fn step_unchecked(&mut self, n: BitsU16);

    fn clear(&mut self);
}

#[derive(Clone)]
pub struct BitRingBuffer256 {
    head: u8,
    tail: u8,

    buffer: [usize; 256 / BitsUSize::of::<usize>().get()],
}
impl BitRingBuffer256 {
    fn align_for(&mut self, bit: u8, n: BitsU16) {
        if (BitsU8::of::<usize>() - bit.into()).as_u16() > n {
            self.rotate_bits(Self::get_bit(self.tail));
        }
    }

    fn rotate_bits(&mut self, n: u8) {
        let inv_n = BitsU8::of::<usize>().get() - n;
        let first = self.buffer[0];
        for i in 0..(self.buffer.len() - 1) {
            self.buffer[i] = self.buffer[i] >> n;
            self.buffer[i] |= self.buffer[i + 1] << inv_n;
        }
        self.buffer[self.buffer.len() - 1] = self.buffer[self.buffer.len() - 1] >> n;
        self.buffer[self.buffer.len() - 1] |= first << inv_n;

        self.head = self.head.wrapping_sub(n);
        self.tail = self.tail.wrapping_sub(n);
    }

    fn get_index(n: u8) -> u8 {
        n / BitsU8::of::<usize>().get()
    }
    fn get_bit(n: u8) -> u8 {
        n % BitsU8::of::<usize>().get()
    }
}
impl Default for BitRingBuffer256 {
    fn default() -> Self {
        Self {
            head: 0,
            tail: 0,
            #[allow(invalid_value)]
            buffer: unsafe { MaybeUninit::uninit().assume_init() },
        }
    }
}
impl BitRingBuffer for BitRingBuffer256 {
    type Buffer = [usize; 256 / BitsUSize::of::<usize>().get()];

    fn len_read(&self) -> BitsU16 {
        BitsU8::new(self.tail.wrapping_sub(self.head)).as_u16()
    }
    fn len_write(&self) -> BitsU16 {
        BitsU8::new(self.head.wrapping_sub(self.tail)).as_u16()
    }

    fn from_buffer(buffer: Self::Buffer) -> Self {
        Self {
            head: 0xFF,
            tail: 0,
            buffer,
        }
    }

    unsafe fn push_unchecked<T: FromBytes + IntoBytes + Immutable>(
        &mut self,
        item: &T,
        mut n: BitsU16,
    ) {
        self.align_for(Self::get_bit(self.head), n);
        let mut i = 0;
        let mut o = Self::get_bit(self.head) as usize;
        while n >= BitsU16::of::<usize>() {
            self.buffer[o]
                .as_mut_bytes()
                .copy_from_slice(&item.as_bytes()[i..]);
            i += size_of::<usize>();
            o += 1;
            o %= size_of::<usize>();
            n -= BitsU16::of::<usize>();
        }

        if n > BitsU16::ZERO {
            let mask = ((1usize << n.get()) - 1) << Self::get_bit(self.head);
            let mut old_bits = self.buffer[o];
            let mut new_bits = 0usize;
            new_bits
                .as_mut_bytes()
                .copy_from_slice(&item.as_bytes()[i..]);
            new_bits <<= Self::get_bit(self.head);
            new_bits &= mask;
            old_bits &= !mask;
            self.buffer[o] = old_bits | new_bits;
        }

        self.head = self.head.wrapping_add(n.get() as u8);
    }

    unsafe fn peek_unchecked<T: FromBytes + IntoBytes + Immutable>(&mut self, mut n: BitsU16) -> T {
        self.align_for(Self::get_bit(self.tail), n);
        let mut result = T::new_zeroed();
        let mut i = Self::get_index(self.tail) as usize;
        let mut o = 0;
        while n >= BitsU16::of::<usize>() {
            result.as_mut_bytes()[o..(o + size_of::<usize>())]
                .copy_from_slice(self.buffer[i].as_bytes());
            i += 1;
            i %= size_of::<usize>();
            o += size_of::<usize>();
            n -= BitsU16::of::<usize>();
        }

        if n > BitsU16::ZERO {
            let mask = ((1usize << n.get()) - 1) << Self::get_bit(self.tail);
            let item = self.buffer[i] & mask >> Self::get_bit(self.tail);
            result.as_mut_bytes()[o..]
                .copy_from_slice(&item.as_bytes()[..(size_of::<T>() % size_of::<usize>())]);
        }

        result
    }

    unsafe fn step_unchecked(&mut self, n: BitsU16) {
        self.tail = self.tail.wrapping_add(n.get() as u8);
    }

    unsafe fn into_buffer_unchecked(mut self) -> Self::Buffer {
        let bit = Self::get_bit(self.tail);
        if bit != 0 {
            self.rotate_bits(bit);
        }
        let index = Self::get_index(self.tail);
        if index != 0 {
            self.buffer.rotate_right(index as usize);
        }
        self.buffer
    }

    fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
    }
}
