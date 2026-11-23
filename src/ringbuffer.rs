use core::{
    cmp::Ordering::{Equal, Greater, Less},
    mem::MaybeUninit,
    ops::{BitAnd, BitOr, Not},
};

use zerocopy::{FromBytes, Immutable, IntoBytes};

pub struct BitRingBuffer<BUFFER: BitRingBufferInner> {
    len: u16,
    read_head_lane: u8,
    read_head_bit: u8,
    buffer: BUFFER,
}
impl<BUFFER: BitRingBufferInner> BitRingBuffer<BUFFER> {
    pub const BITS: u16 = {
        let size = size_of::<BUFFER>() * 8;
        assert!(size <= u16::MAX as usize);
        assert!(size.is_power_of_two());
        size as u16
    };
    const LANES: u8 = {
        let lanes = size_of::<BUFFER>() / size_of::<BUFFER::Lane>();
        assert!(lanes <= u8::MAX as usize);
        assert!(lanes.is_power_of_two());
        lanes as u8
    };
    const BITS_PER_LANE: u8 = {
        let bits_per_lane = Self::BITS / Self::LANES as u16;
        assert!(bits_per_lane <= u8::MAX as u16);
        assert!(bits_per_lane.is_power_of_two());
        bits_per_lane as u8
    };
    const HAS_LANES: bool = Self::LANES > 1;

    pub const fn new() -> Self {
        #[allow(invalid_value)]
        let mut buff: Self = unsafe { MaybeUninit::uninit().assume_init() };
        buff.clear();
        buff
    }
    pub const fn from_aligned(aligned: BUFFER) -> Self {
        Self {
            len: Self::BITS,
            read_head_lane: if Self::HAS_LANES {
                0
            } else {
                #[allow(invalid_value)]
                unsafe {
                    MaybeUninit::uninit().assume_init()
                }
            },
            read_head_bit: 0,
            buffer: aligned,
        }
    }

    pub const fn clear(&mut self) {
        self.len = 0;
    }
    fn align(&mut self) {
        let bit = self.read_head_bit();
        let lane = self.read_head_lane();

        if bit > 0 {
            self.buffer.rotate_bits_right(bit);
            self.rotate_head_bit(bit);
        }
        if lane > 0 {
            self.buffer.rotate_lanes_right(lane);
            self.rotate_head_lane(lane);
        }
    }
    pub fn into_aligned(mut self) -> BUFFER {
        self.align();
        self.buffer
    }
    pub fn aligned_as_mut(&mut self) -> &mut BUFFER {
        self.align();
        &mut self.buffer
    }
    pub fn aligned_as_ref(&mut self) -> &BUFFER {
        self.align();
        &self.buffer
    }

    const fn rotate_head_bit(&mut self, bit: u8) {
        self.read_head_bit = self.read_head_bit.wrapping_sub(bit) % Self::BITS_PER_LANE;
    }
    const fn rotate_head_lane(&mut self, lane: u8) {
        self.read_head_lane = self.read_head_lane.wrapping_sub(lane) % Self::LANES;
    }
    const fn rotate_head(&mut self, n: u16) {
        self.rotate_head_bit((n % Self::BITS_PER_LANE as u16) as u8);
        self.rotate_head_lane((n / Self::BITS_PER_LANE as u16) as u8);
    }

    const fn try_reset_read_head(&mut self) {
        if Self::HAS_LANES && self.len == 0 {
            self.read_head_bit = 0;
            self.read_head_lane = 0;
        }
    }

    const fn read_head_bit(&self) -> u8 {
        self.read_head_bit
    }
    const fn read_head_lane(&self) -> u8 {
        if Self::HAS_LANES {
            self.read_head_lane
        } else {
            0
        }
    }
    const fn write_head_bit(&self) -> u8 {
        self.read_head_bit.wrapping_add(self.len as u8) % Self::BITS_PER_LANE
    }
    const fn write_head_lane(&self) -> u8 {
        if Self::HAS_LANES {
            self.read_head_lane
                .wrapping_add((self.len / Self::BITS_PER_LANE as u16) as u8)
                % Self::LANES
        } else {
            0
        }
    }

    pub const fn read_head(&self) -> u16 {
        self.read_head_bit() as u16 | (self.read_head_lane() as u16 * Self::BITS_PER_LANE as u16)
    }
    pub const fn write_head(&self) -> u16 {
        self.write_head_bit() as u16 | (self.write_head_lane() as u16 * Self::BITS_PER_LANE as u16)
    }
    pub const fn read_len(&self) -> u16 {
        self.len
    }
    pub const fn write_len(&self) -> u16 {
        Self::BITS - self.read_len()
    }

    pub const fn can_read(&self, n: u16) -> bool {
        self.read_len() >= n
    }
    pub const fn can_write(&self, n: u16) -> bool {
        self.write_len() >= n
    }

    pub fn pop<T: FromBytes + IntoBytes>(&mut self, n: u16) -> Option<T> {
        self.can_read(n).then(|| unsafe { self.pop_unchecked(n) })
    }
    unsafe fn pop_unchecked<T: FromBytes + IntoBytes>(&mut self, n: u16) -> T {
        let mut result = T::new_zeroed();
        if n == 0 {
            result
        } else if !Self::HAS_LANES {
            self.buffer.rotate_bits_right(self.read_head_bit);
            self.read_head_bit = n as u8;
            let lane = self
                .buffer
                .get_lane(0)
                .lane_and(BUFFER::Lane::lane_new_mask(n as u8));
            copy_bytes(lane.as_bytes(), result.as_mut_bytes());
            self.len = unsafe { self.len.unchecked_sub(n) };
            result
        } else {
            let bit = self.read_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let lane = self.read_head_lane();
            if inv_bit as u16 <= n {
                let lane = self
                    .buffer
                    .get_lane(lane)
                    .lane_shift_right(bit)
                    .lane_and(BUFFER::Lane::lane_new_mask(n as u8));
                copy_bytes(lane.as_bytes(), result.as_mut_bytes());

                self.read_head_bit = self.read_head_bit.wrapping_add(n as u8) % Self::BITS_PER_LANE;
                self.len = unsafe { self.len.unchecked_sub(n) };
                result
            } else {
                self.buffer.rotate_bits_right(bit);
                self.rotate_head_bit(bit);

                let mut bits_left = n;
                let mut i = 0;
                let mut lane = lane;
                while bits_left > Self::BITS_PER_LANE as u16 {
                    let current_lane = self.buffer.get_lane(lane);
                    lane += 1;
                    lane %= Self::LANES;
                    result.as_mut_bytes()[i..(i + size_of::<BUFFER::Lane>())]
                        .copy_from_slice(current_lane.as_bytes());
                    i += size_of::<BUFFER::Lane>();
                    bits_left -= Self::BITS_PER_LANE as u16;
                }
                let bits_left = bits_left as u8;

                let last_lane = self
                    .buffer
                    .get_lane(lane)
                    .lane_and(BUFFER::Lane::lane_new_mask(bits_left));
                copy_bytes(last_lane.as_bytes(), result.as_mut_bytes());
                self.read_head_bit = bits_left;
                self.read_head_lane = (lane + 1) % Self::LANES;
                self.len = unsafe { self.len.unchecked_sub(n) };
                result
            }
        }
    }

    pub fn peek<T: FromBytes + IntoBytes>(&self, n: u16) -> Option<T> {
        self.can_read(n).then(|| unsafe { self.peek_unchecked(n) })
    }
    unsafe fn peek_unchecked<T: FromBytes + IntoBytes>(&self, n: u16) -> T {
        let mut result = T::new_zeroed();
        if n == 0 {
            result
        } else if !Self::HAS_LANES {
            let lane = self
                .buffer
                .get_lane(self.read_head_lane())
                .lane_rotate_right(self.read_head_bit())
                .lane_and(BUFFER::Lane::lane_new_mask(n as u8));
            copy_bytes(lane.as_bytes(), result.as_mut_bytes());
            result
        } else {
            let bit = self.read_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let mut lane = self.read_head_lane();
            let mut bits_left = n;
            let mut i = 0;
            let mut lane_b = self.buffer.get_lane(lane);
            loop {
                lane += 1;
                lane %= Self::LANES;
                let lane_a = lane_b;
                lane_b = self.buffer.get_lane(lane);

                let lane_ab = lane_a
                    .lane_shift_right(bit)
                    .lane_or(lane_b.lane_shift_left(inv_bit));

                if bits_left > Self::BITS_PER_LANE as u16 {
                    result.as_mut_bytes()[i..(i + size_of::<BUFFER::Lane>())]
                        .copy_from_slice(lane_ab.as_bytes());
                    bits_left -= Self::BITS_PER_LANE as u16;
                    i += size_of::<BUFFER::Lane>();
                } else {
                    let lane_ab = lane_ab.lane_and(BUFFER::Lane::lane_new_mask(bits_left as u8));
                    copy_bytes(lane_ab.as_bytes(), &mut result.as_mut_bytes()[i..]);
                    break result;
                }
            }
        }
    }

    pub fn skip(&mut self, n: u16) -> Option<()> {
        self.can_read(n).then(|| unsafe { self.skip_unchecked(n) })
    }
    unsafe fn skip_unchecked(&mut self, n: u16) {
        self.rotate_head(n);
        self.len = unsafe { self.len.unchecked_sub(n) };
    }

    pub fn push<T: IntoBytes + Immutable>(&mut self, item: T, n: u16) -> Option<()> {
        self.can_write(n).then(|| unsafe {
            self.try_reset_read_head();
            self.push_unchecked(item, n);
        })
    }
    unsafe fn push_unchecked<T: IntoBytes + Immutable>(&mut self, item: T, n: u16) {
        if n == 0 {
            return;
        } else if !Self::HAS_LANES {
            let bit = self.write_head_bit();
            let mut new_lane: BUFFER::Lane = unsafe { MaybeUninit::uninit().assume_init() };
            copy_bytes(item.as_bytes(), new_lane.as_mut_bytes());
            drop(item);
            let mask = BUFFER::Lane::lane_new_mask(n as u8).lane_rotate_left(bit);
            new_lane = new_lane.lane_rotate_left(bit).lane_and(mask);
            self.buffer.set_lane_masked(0, new_lane, mask);
            self.len += n;
        } else {
            let bit = self.write_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let lane = self.write_head_lane();
            if inv_bit as u16 <= n {
                let mut new_lane: BUFFER::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                copy_bytes(item.as_bytes(), new_lane.as_mut_bytes());
                drop(item);
                let mask = BUFFER::Lane::lane_new_mask(n as u8).lane_shift_left(bit);
                new_lane = new_lane.lane_shift_left(bit).lane_and(mask);
                self.buffer.set_lane_masked(lane, new_lane, mask);
                self.len += n;
            } else {
                self.buffer.rotate_bits_right(bit);
                self.rotate_head_bit(bit);

                let mut lane = lane;
                let mut bits_left = n;
                let mut i = 0;
                while bits_left > Self::BITS_PER_LANE as u16 {
                    let mut new_lane: BUFFER::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                    new_lane
                        .as_mut_bytes()
                        .copy_from_slice(&item.as_bytes()[i..(i + size_of::<BUFFER::Lane>())]);
                    self.buffer.set_lane(lane, new_lane);

                    lane += 1;
                    lane %= Self::LANES;
                    bits_left -= Self::BITS_PER_LANE as u16;
                    i += 1;
                }

                let mut new_lane: BUFFER::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                copy_bytes(&item.as_bytes()[i..size_of::<T>()], new_lane.as_mut_bytes());
                self.rotate_head(n);
            }
        }
    }
}

fn copy_bytes(src: &[u8], dst: &mut [u8]) {
    match src.len().cmp(&dst.len()) {
        Less => {
            dst[0..(src.len())].copy_from_slice(src);
        }
        Equal => {
            dst.copy_from_slice(src);
        }
        Greater => {
            dst.copy_from_slice(&src[0..(dst.len())]);
        }
    }
}

pub trait BitRingBufferLane: Copy + FromBytes + IntoBytes + Immutable {
    fn lane_rotate_left(self, n: u8) -> Self;
    fn lane_rotate_right(self, n: u8) -> Self;
    fn lane_shift_left(self, n: u8) -> Self;
    fn lane_shift_right(self, n: u8) -> Self;

    fn lane_or(self, rhs: Self) -> Self;
    fn lane_and(self, rhs: Self) -> Self;

    fn lane_new_mask(n: u8) -> Self;
}

macro_rules! impl_lane_for_uint {
    ($ty:ty) => {
        impl BitRingBufferLane for $ty {
            #[inline(always)]
            fn lane_rotate_left(self, n: u8) -> $ty {
                self.rotate_left(n as u32)
            }
            #[inline(always)]
            fn lane_rotate_right(self, n: u8) -> $ty {
                self.rotate_right(n as u32)
            }
            #[inline(always)]
            fn lane_shift_left(self, n: u8) -> $ty {
                self.unbounded_shl(n as u32)
            }
            #[inline(always)]
            fn lane_shift_right(self, n: u8) -> $ty {
                self.unbounded_shr(n as u32)
            }

            #[inline(always)]
            fn lane_or(self, rhs: $ty) -> $ty {
                self | rhs
            }
            #[inline(always)]
            fn lane_and(self, rhs: $ty) -> $ty {
                self & rhs
            }

            #[inline(always)]
            fn lane_new_mask(n: u8) -> $ty {
                (1 as Self).lane_shift_left(n).wrapping_sub(1)
            }
        }
    };
}

impl_lane_for_int!(u8);
impl_lane_for_int!(u16);
impl_lane_for_int!(u32);
impl_lane_for_int!(u64);
impl_lane_for_int!(u128);
impl_lane_for_int!(usize);
impl_lane_for_int!(i8);
impl_lane_for_int!(i16);
impl_lane_for_int!(i32);
impl_lane_for_int!(i64);
impl_lane_for_int!(i128);
impl_lane_for_int!(isize);

pub trait BitRingBufferInner: Sized + Clone {
    type Lane: BitRingBufferLane;

    fn get_lane(&self, lane: u8) -> Self::Lane;
    fn set_lane_masked(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane);
    fn set_lane(&mut self, lane: u8, value: Self::Lane);

    fn rotate_bits_right(&mut self, n: u8);
    fn rotate_lanes_right(&mut self, n: u8);
}

impl<Lane: BitRingBufferLane> BitRingBufferInner for Lane
where
    Lane: BitAnd<Lane, Output = Lane> + Not<Output = Lane> + BitOr<Lane, Output = Lane>,
{
    type Lane = Self;

    #[inline(always)]
    fn get_lane(&self, _lane: u8) -> Self {
        *self
    }
    #[inline(always)]
    fn set_lane_masked(&mut self, _lane: u8, value: Self, mask: Self) {
        *self = (*self & !mask) | value;
    }
    #[inline(always)]
    fn set_lane(&mut self, _lane: u8, value: Self::Lane) {
        *self = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8) {
        *self = self.lane_rotate_right(n);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, _: u8) {}
}
impl<Lane: BitRingBufferLane, const N: usize> BitRingBufferInner for [Lane; N]
where
    Lane: BitAnd<Lane, Output = Lane> + Not<Output = Lane> + BitOr<Lane, Output = Lane>,
{
    type Lane = Lane;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane_masked(&mut self, lane: u8, value: Lane, mask: Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane) {
        self[lane as usize] = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8) {
        if let Some(&first) = self.first() {
            let inv_n = (size_of::<Lane>() * 8) as u8 - n;
            let end = self.len() - 1;
            for i in 0..end {
                self[i] = self[i]
                    .lane_shift_right(n)
                    .lane_or(self[i + 1].lane_shift_left(inv_n));
            }
            self[end] = self[end]
                .lane_shift_right(n)
                .lane_or(first.lane_shift_left(inv_n));
        }
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}

#[test]
fn test() {
    let mut buff = BitRingBuffer::<u32>::new();
    let a_1: u32 = 0b1101_0101_0101_0101;
    let a_2: u8 = 0b1_0101;

    buff.push(a_1, 16).unwrap();
    buff.push(a_2, 5).unwrap();

    let b_1 = buff.pop(16).unwrap();
    let b_2 = buff.pop(5).unwrap();

    assert_eq!(buff.read_len(), 0);

    assert_eq!(a_1, b_1);
    assert_eq!(a_2, b_2);
}
