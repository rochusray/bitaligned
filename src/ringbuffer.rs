use core::{
    cmp::Ordering::{Equal, Greater, Less},
    mem::MaybeUninit,
    ops::{BitAndAssign, BitOrAssign, Not},
};

use zerocopy::{FromBytes, Immutable, IntoBytes};

pub struct BitRingBuffer<BUFFER: BitRingBufferInner> {
    len: u16,
    head_lane: u8,
    head_bit: u8,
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
            head_lane: if Self::HAS_LANES {
                0
            } else {
                #[allow(invalid_value)]
                unsafe {
                    MaybeUninit::uninit().assume_init()
                }
            },
            head_bit: 0,
            buffer: aligned,
        }
    }

    pub const fn clear(&mut self) {
        self.len = 0;
        if Self::HAS_LANES {
            self.head_lane = 0;
            self.head_bit = 0;
        }
    }
    fn align(&mut self) {
        let bit = self.read_head_bit();
        let lane = self.read_head_lane();

        if bit > 0 {
            self.buffer.rotate_bits_right(bit, lane);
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
        self.head_bit = self.head_bit.wrapping_sub(bit) % Self::BITS_PER_LANE;
    }
    const fn rotate_head_lane(&mut self, lane: u8) {
        self.head_lane = self.head_lane.wrapping_sub(lane) % Self::LANES;
    }

    const fn read_head_bit(&self) -> u8 {
        self.head_bit
    }
    const fn read_head_lane(&self) -> u8 {
        if Self::HAS_LANES { self.head_lane } else { 0 }
    }
    const fn write_head_bit(&self) -> u8 {
        self.read_head_bit().wrapping_add(self.read_len_bit()) % Self::BITS_PER_LANE
    }
    const fn write_head_lane(&self) -> u8 {
        if Self::HAS_LANES {
            self.read_head_lane().wrapping_add(self.read_len_lane()) % Self::LANES
        } else {
            0
        }
    }
    const fn read_len_bit(&self) -> u8 {
        self.read_len() as u8 % Self::BITS_PER_LANE
    }
    const fn read_len_lane(&self) -> u8 {
        (self.read_len() / Self::BITS_PER_LANE as u16) as u8
    }
    const fn write_len_bit(&self) -> u8 {
        self.write_len() as u8 % Self::BITS_PER_LANE
    }
    const fn write_len_lane(&self) -> u8 {
        (self.write_len() / Self::BITS_PER_LANE as u16) as u8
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
        self.len = unsafe { self.len.unchecked_sub(n) };
    }
}

fn copy_bytes(src: &[u8], dst: &mut [u8]) -> u8 {
    match src.len().cmp(&dst.len()) {
        Less => {
            dst[0..(src.len())].copy_from_slice(src);
            src.len() as u8
        }
        Equal => {
            dst.copy_from_slice(src);
            src.len() as u8
        }
        Greater => {
            dst.copy_from_slice(&src[0..(dst.len())]);
            dst.len() as u8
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
            fn lane_rotate_left(self, n: u8) -> Self {
                self.rotate_left(n as u32)
            }
            #[inline(always)]
            fn lane_rotate_right(self, n: u8) -> Self {
                self.rotate_right(n as u32)
            }
            #[inline(always)]
            fn lane_shift_left(self, n: u8) -> Self {
                self.unbounded_shl(n as u32)
            }
            #[inline(always)]
            fn lane_shift_right(self, n: u8) -> Self {
                self.unbounded_shr(n as u32)
            }

            #[inline(always)]
            fn lane_or(self, rhs: Self) -> Self {
                self | rhs
            }
            #[inline(always)]
            fn lane_and(self, rhs: Self) -> Self {
                self & rhs
            }

            #[inline(always)]
            fn lane_new_mask(n: u8) -> Self {
                (1 as Self).lane_shift_left(n).wrapping_sub(1)
            }
        }
    };
}

impl_lane_for_uint!(u8);
impl_lane_for_uint!(u16);
impl_lane_for_uint!(u32);
impl_lane_for_uint!(u64);
impl_lane_for_uint!(u128);
impl_lane_for_uint!(usize);

pub trait BitRingBufferInner: Sized + Clone {
    type Lane: BitRingBufferLane;

    fn get_lane(&self, lane: u8) -> Self::Lane;
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane);

    fn rotate_bits_right(&mut self, n: u8, lane: u8);
    fn rotate_lanes_right(&mut self, n: u8);
}

impl<Lane: BitRingBufferLane> BitRingBufferInner for Lane
where
    Lane: BitAndAssign + Not<Output = Self> + BitOrAssign,
{
    type Lane = Self;

    #[inline(always)]
    fn get_lane(&self, _lane: u8) -> Self {
        *self
    }
    #[inline(always)]
    fn set_lane(&mut self, _lane: u8, value: Self, mask: Self) {
        *self &= !mask;
        *self |= value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, _lane: u8) {
        *self = self.lane_rotate_right(n);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, _: u8) {}
}

impl<const N: usize> BitRingBufferInner for [u8; N] {
    type Lane = u8;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
impl<const N: usize> BitRingBufferInner for [u16; N] {
    type Lane = u16;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
impl<const N: usize> BitRingBufferInner for [u32; N] {
    type Lane = u32;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
impl<const N: usize> BitRingBufferInner for [u64; N] {
    type Lane = u64;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
impl<const N: usize> BitRingBufferInner for [u128; N] {
    type Lane = u128;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
impl<const N: usize> BitRingBufferInner for [usize; N] {
    type Lane = usize;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> Self::Lane {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: Self::Lane, mask: Self::Lane) {
        self[lane as usize] = (self[lane as usize] & !mask) | value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8, lane: u8) {
        self[lane as usize] = self[lane as usize].rotate_right(n as u32);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        self.rotate_right(n as usize);
    }
}
