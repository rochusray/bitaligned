use core::mem::{MaybeUninit, forget, replace, swap};
use zerocopy::{FromBytes, Immutable, IntoBytes};

#[cfg(all(test, feature = "run-extensive-tests"))]
const RUN_EXTENSIVE_TESTS: bool = true;
#[cfg(not(all(test, feature = "run-extensive-tests")))]
const RUN_EXTENSIVE_TESTS: bool = false;

// Custom
#[derive(Clone)]
pub struct BitRingBuffer<B: Buffer> {
    len: u16,
    read_head_lane: u8,
    read_head_bit: u8,
    buffer: B,
}
impl<B: Buffer> BitRingBuffer<B> {
    pub const BITS: u16 = (size_of::<B>() * 8) as u16;
    const BITS_PER_LANE: u8 = (size_of::<B::Lane>() * 8) as u8;
    const LANES: u8 = (size_of::<B>() / size_of::<B::Lane>()) as u8;
    const HAS_LANES: bool = Self::LANES > 1;

    const fn new_uninit() -> Self {
        if size_of::<B>() == 0 {
            panic!("Buffer size must be greater than `0`.");
        }
        if size_of::<B>().saturating_mul(8) >= u16::MAX as usize {
            panic!("Buffer size must not exceed `8191` (`65528` bits).");
        }
        if size_of::<B::Lane>() == 0 {
            panic!("Buffer lane size must be greater than `0`.");
        }
        if size_of::<B::Lane>().saturating_mul(8) >= u8::MAX as usize {
            panic!("Buffer lane size must not exceed `31` (`248` bits).");
        }
        // To avoid div by zero, if panic dosn't abort
        if size_of::<B::Lane>() > 0 {
            let lanes = size_of::<B>() / size_of::<B::Lane>();
            if lanes == 0 {
                panic!("Buffer must have at least `1` lane.");
            }
            if lanes >= u8::MAX as usize {
                panic!("Buffer must not exceed `248` lanes.");
            }
        }
        #[allow(invalid_value)]
        unsafe {
            MaybeUninit::uninit().assume_init()
        }
    }
    pub const fn new() -> Self {
        let mut buff = Self::new_uninit();
        buff.clear();
        buff
    }
    pub const fn from_aligned(aligned: B) -> Self {
        let mut new = Self::new_uninit();
        // Move aligned into new.buffer, without running the destructor of the uninitialized new.buffer
        let mut aligned = aligned;
        swap(&mut new.buffer, &mut aligned);
        forget(aligned);

        new.len = Self::BITS;
        new.read_head_bit = 0;
        if Self::HAS_LANES {
            new.read_head_lane = 0;
        }
        new
    }

    // Run this function to test, if the current state is allowed
    fn run_assertions(&self) {
        assert!(self.len <= Self::BITS);
        assert!(self.read_head_bit < Self::BITS_PER_LANE);
        if Self::HAS_LANES {
            assert!(self.read_head_lane < Self::LANES);
        }
        assert!(self.write_head_bit() < Self::BITS_PER_LANE);
        assert!(self.write_head_lane() < Self::LANES);
    }
    fn may_run_assertions(&self) {
        if RUN_EXTENSIVE_TESTS {
            self.run_assertions();
        }
    }

    pub const fn clear(&mut self) {
        self.len = 0;
    }
    fn align(&mut self) {
        let bit = self.read_head_bit();
        if bit > 0 {
            self.buffer.rotate_bits_right(bit);
            self.rotate_head_bit(bit);
        }
        let lane = self.read_head_lane();
        if lane > 0 {
            self.buffer.rotate_lanes_right(lane);
            self.rotate_head_lane(lane);
        }
    }
    pub fn into_aligned(self) -> Option<B> {
        self.is_full()
            .then(|| unsafe { self.into_aligned_unchecked() })
    }
    unsafe fn into_aligned_unchecked(mut self) -> B {
        self.may_run_assertions();
        let bit = self.read_head_bit();
        if bit > 0 {
            self.buffer.rotate_bits_right(bit);
        }
        let lane = self.read_head_lane();
        if lane > 0 {
            self.buffer.rotate_lanes_right(lane);
        }
        self.buffer
    }
    pub fn clone_into_aligned(&self) -> Option<B> {
        self.is_full()
            .then(|| unsafe { self.clone_into_aligned_unchecked() })
    }
    unsafe fn clone_into_aligned_unchecked(&self) -> B {
        self.may_run_assertions();
        let mut buffer = self.buffer.clone();
        let bit = self.read_head_bit();
        if bit > 0 {
            buffer.rotate_bits_right(bit);
        }
        let lane = self.read_head_lane();
        if lane > 0 {
            buffer.rotate_lanes_right(lane);
        }
        buffer
    }
    pub fn as_aligned_mut(&mut self) -> Option<&mut B> {
        self.is_full()
            .then(|| unsafe { self.as_aligned_mut_unchecked() })
    }
    unsafe fn as_aligned_mut_unchecked(&mut self) -> &mut B {
        self.may_run_assertions();
        self.align();
        &mut self.buffer
    }
    pub fn as_aligned_ref(&mut self) -> Option<&B> {
        self.is_full()
            .then(|| unsafe { self.as_aligned_ref_unchecked() })
    }
    unsafe fn as_aligned_ref_unchecked(&mut self) -> &B {
        self.may_run_assertions();
        self.align();
        &self.buffer
    }
    pub fn is_aligned(&self) -> bool {
        (self.read_head_bit() | self.read_head_lane()) == 0
    }

    const fn rotate_head_bit(&mut self, bit: u8) {
        self.read_head_bit = self.read_head_bit.wrapping_sub(bit);
        self.read_head_bit %= Self::BITS_PER_LANE;
    }
    const fn rotate_head_lane(&mut self, lane: u8) {
        self.read_head_lane = self.read_head_lane.wrapping_sub(lane);
        self.read_head_lane %= Self::LANES;
    }
    const fn rotate_head(&mut self, n: u16) {
        let (bit, overflow) = (self.read_head_bit as u16).overflowing_sub(n);
        self.read_head_bit = (bit % Self::BITS_PER_LANE as u16) as u8;
        self.rotate_head_lane((n / Self::BITS_PER_LANE as u16) as u8 + overflow as u8);
    }

    fn try_reset_read_head(&mut self) {
        if Self::HAS_LANES && self.is_empty() {
            self.read_head_bit = 0;
            self.read_head_lane = 0;
        }
    }

    fn read_head_bit(&self) -> u8 {
        self.read_head_bit
    }
    fn read_head_lane(&self) -> u8 {
        if Self::HAS_LANES {
            self.read_head_lane
        } else {
            0
        }
    }
    fn write_head_bit(&self) -> u8 {
        self.read_head_bit
            .wrapping_add((self.len % Self::BITS_PER_LANE as u16) as u8)
            % Self::BITS_PER_LANE
    }
    fn write_head_lane(&self) -> u8 {
        if Self::HAS_LANES {
            self.read_head_lane
                .wrapping_add((self.len / Self::BITS_PER_LANE as u16) as u8)
                % Self::LANES
        } else {
            0
        }
    }

    pub fn read_head(&self) -> u16 {
        self.read_head_bit() as u16 | (self.read_head_lane() as u16 * Self::BITS_PER_LANE as u16)
    }
    pub fn write_head(&self) -> u16 {
        self.write_head_bit() as u16 | (self.write_head_lane() as u16 * Self::BITS_PER_LANE as u16)
    }
    pub fn read_len(&self) -> u16 {
        self.len
    }
    pub fn write_len(&self) -> u16 {
        Self::BITS - self.read_len()
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn is_full(&self) -> bool {
        self.len == Self::BITS
    }

    pub fn can_read(&self, n: u16) -> bool {
        self.read_len() >= n
    }
    pub fn can_write(&self, n: u16) -> bool {
        self.write_len() >= n
    }

    pub fn pop<T: FromBytes + IntoBytes>(&mut self, n: u16) -> Option<T> {
        ((n as usize <= size_of::<T>() * 8) && self.can_read(n))
            .then(|| unsafe { self.pop_unchecked(n) })
    }
    unsafe fn pop_unchecked<T: FromBytes + IntoBytes>(&mut self, n: u16) -> T {
        self.may_run_assertions();
        self.len = unsafe { self.len.unchecked_sub(n) };
        let mut result = T::new_zeroed();
        if n == 0 {
            // Do nothing
        } else if !Self::HAS_LANES {
            let n = n as u8;
            // Align Buffer
            self.buffer.rotate_bits_right(self.read_head_bit());
            self.read_head_bit = n;
            // Get Lane
            let lane = self
                .buffer
                .get_lane(0)
                // Apply Mask
                .lane_and(B::Lane::lane_new_mask_r_len_r(n));
            let write_len = size_of::<B::Lane>().min(size_of::<T>());
            result.as_mut_bytes()[..write_len].copy_from_slice(&lane.as_bytes()[..write_len]);
        } else {
            let bit = self.read_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let mut bits_left = n;

            // May align
            if bits_left > inv_bit as u16 {
                self.buffer.rotate_bits_right(bit);
                self.read_head_bit = 0;
            }

            // Get Lane
            let mut current_lane = self.buffer.get_lane(self.read_head_lane);

            // Iterate Aligned Lanes
            let mut i = 0;
            while bits_left > Self::BITS_PER_LANE as u16 {
                // Read From Lane
                result.as_mut_bytes()[i..(i + size_of::<B::Lane>())]
                    .copy_from_slice(current_lane.as_bytes());
                i += size_of::<B::Lane>();
                bits_left -= Self::BITS_PER_LANE as u16;
                self.read_head_lane += 1;
                self.read_head_lane %= Self::LANES;

                // Get Next Lane
                current_lane = self.buffer.get_lane(self.read_head_lane);
            }
            let bits_left = bits_left as u8;

            // Align
            current_lane = current_lane
                .lane_rotate_right(self.read_head_bit)
                // Apply Mask
                .lane_and(B::Lane::lane_new_mask_r_len_r(bits_left));

            // Read Last Bits
            let write_len = size_of::<T>().min(i + size_of::<B::Lane>());
            result.as_mut_bytes()[i..write_len]
                .copy_from_slice(&current_lane.as_bytes()[0..(write_len - i)]);
            let bits_left = self.read_head_bit() as u16 + bits_left as u16;
            self.read_head_bit = (bits_left % Self::BITS_PER_LANE as u16) as u8;
            self.read_head_lane = self
                .read_head_lane()
                .wrapping_add((bits_left / Self::BITS_PER_LANE as u16) as u8)
                % Self::LANES;
        }
        result
    }

    pub fn peek<T: FromBytes + IntoBytes>(&self, n: u16) -> Option<T> {
        ((n as usize <= size_of::<T>() * 8) && self.can_read(n))
            .then(|| unsafe { self.peek_unchecked(n) })
    }
    unsafe fn peek_unchecked<T: FromBytes + IntoBytes>(&self, n: u16) -> T {
        self.may_run_assertions();
        let mut result = T::new_zeroed();
        if n == 0 {
            // Do nothing
        } else if !Self::HAS_LANES {
            let n = n as u8;
            // Get Lane
            let lane = self
                .buffer
                .get_lane(0)
                // Align Lane
                .lane_rotate_right(self.read_head_bit)
                // Apply Mask
                .lane_and(B::Lane::lane_new_mask_r_len_r(n));
            result.as_mut_bytes()[0..size_of::<B::Lane>()].copy_from_slice(lane.as_bytes());
        } else {
            let bit = self.read_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let mut lane = self.read_head_lane();
            let mut bits_left = n;
            let mut i = 0;
            let mut copy_len = size_of::<B::Lane>();
            // Get First Lane
            let mut next_lane = self.buffer.get_lane(lane);
            while bits_left > 0 {
                lane += 1;
                lane %= Self::LANES;

                // Get Next Lane
                let mut current_lane = replace(&mut next_lane, self.buffer.get_lane(lane));

                // Align Current Lane
                current_lane = current_lane.lane_shift_right(bit);
                current_lane = current_lane.lane_or(next_lane.clone().lane_shift_left(inv_bit));

                // Apply Mask
                if bits_left <= Self::BITS_PER_LANE as u16 {
                    current_lane =
                        current_lane.lane_and(B::Lane::lane_new_mask_r_len_r(bits_left as u8));
                    copy_len = copy_len.min(size_of::<T>() - i);
                    bits_left = 0;
                } else {
                    bits_left -= Self::BITS_PER_LANE as u16;
                }

                // Copy Bytes
                let next_i = i + copy_len;
                result.as_mut_bytes()[i..next_i]
                    .copy_from_slice(&current_lane.as_bytes()[..copy_len]);
                i = next_i;
            }
        }
        result
    }

    pub fn skip(&mut self, n: u16) -> Option<()> {
        self.can_read(n).then(|| unsafe { self.skip_unchecked(n) })
    }
    unsafe fn skip_unchecked(&mut self, n: u16) {
        self.may_run_assertions();
        let head = n.wrapping_add(self.read_head_bit() as u16);
        self.read_head_bit = (head % Self::BITS_PER_LANE as u16) as u8;
        self.read_head_lane = (head / Self::BITS_PER_LANE as u16) as u8 % Self::LANES;
        self.len = unsafe { self.len.unchecked_sub(n) };
    }

    pub fn push<T: IntoBytes + Immutable>(&mut self, item: T, n: u16) -> Option<()> {
        ((n as usize <= size_of::<T>() * 8) && self.can_write(n)).then(|| unsafe {
            self.try_reset_read_head();
            self.push_unchecked(item, n);
        })
    }
    unsafe fn push_unchecked<T: IntoBytes + Immutable>(&mut self, item: T, n: u16) {
        self.may_run_assertions();
        if n == 0 {
            // Do Nothing
        } else if !Self::HAS_LANES {
            let n = n as u8;
            let bit = self.write_head_bit();
            let mut new_lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };

            // Copy Bytes
            let copy_len = size_of::<T>().min(size_of::<B::Lane>());
            new_lane.as_mut_bytes()[..copy_len].copy_from_slice(&item.as_bytes()[..copy_len]);
            drop(item);

            // Align
            self.buffer.rotate_bits_right(bit);
            self.rotate_head_bit(bit);

            // Write
            self.buffer
                .set_lane_masked(0, new_lane, B::Lane::lane_new_mask_r_len_r(n));
            self.len = unsafe { self.len.unchecked_add(n as u16) };
        } else {
            let mut bit = self.write_head_bit();
            let inv_bit = Self::BITS_PER_LANE - bit;
            let mut lane = self.write_head_lane();
            let mut bits_left = n;

            // May Align
            if bits_left > inv_bit as u16 {
                self.buffer.rotate_bits_right(bit);
                self.rotate_head(bit as u16);
                bit = 0;
            }

            // Iterate Aligned Lanes
            let mut i = 0;
            while bits_left > Self::BITS_PER_LANE as u16 {
                // Create New Lane
                let mut new_lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };

                // Copy Bytes
                new_lane
                    .as_mut_bytes()
                    .copy_from_slice(&item.as_bytes()[i..(i + size_of::<B::Lane>())]);
                i += size_of::<B::Lane>();

                // Write Lane
                self.buffer.set_lane(lane, new_lane);
                lane += 1;
                lane %= Self::LANES;

                bits_left -= Self::BITS_PER_LANE as u16;
            }
            let bits_left = bits_left as u8;

            // Create Last Lane
            let mut new_lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };

            // Copy Bytes
            let copy_len = size_of::<B::Lane>().min(size_of::<T>());
            new_lane.as_mut_bytes()[..copy_len]
                .copy_from_slice(&item.as_bytes()[i..(i + copy_len)]);
            drop(item);

            // Align
            new_lane = new_lane.lane_shift_left(bit);

            // Write
            self.buffer.set_lane_masked(
                lane,
                new_lane,
                B::Lane::lane_new_mask_r_len_r(bits_left).lane_rotate_left(bit),
            );

            self.len += n;
        }
    }

    pub fn push_then<T: IntoBytes + Immutable, O>(
        &mut self,
        item: T,
        n: u16,
        f: fn(B) -> O,
    ) -> Option<O> {
        if n as usize > size_of::<T>() * 8 || n == 0 {
            None
        } else {
            let len = self.write_len();
            if n >= len {
                Some(unsafe { self.push_then_unchecked(item, n - len, len, f) })
            } else {
                unsafe { self.push_unchecked(item, n) };
                None
            }
        }
    }
    unsafe fn push_then_unchecked<T: IntoBytes + Immutable, O>(
        &mut self,
        item: T,
        n: u16,
        len: u16,
        f: fn(B) -> O,
    ) -> O {
        self.may_run_assertions();
        // Align for read later
        self.align();

        let result = if !Self::HAS_LANES {
            let len = len as u8;
            let n = n as u8;

            // Create New Buffer
            let new_buffer = {
                let mut new_lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                // Copy Bytes
                let copy_len = size_of::<B::Lane>().min(size_of::<T>());
                new_lane.as_mut_bytes()[..copy_len].copy_from_slice(&item.as_bytes()[..copy_len]);
                drop(item);
                // Align
                new_lane = new_lane.lane_rotate_right(len);
                // Create New Buffer
                let mut new_buffer: B = unsafe { MaybeUninit::uninit().assume_init() };
                // Copy Lane
                new_buffer.set_lane(0, new_lane);
                new_buffer
            };

            // Replace Buffer
            let mut old_buffer = replace(&mut self.buffer, new_buffer);
            self.len = n as u16;

            // Write
            old_buffer.set_lane_masked(
                0,
                self.buffer.get_lane(0),
                B::Lane::lane_new_mask_l_len_l(len),
            );

            // Call f
            f(old_buffer)
        } else {
            // Saturate Buffer, without aligning it
            let mut bits_left = len;
            let inv_bit = (len % Self::BITS_PER_LANE as u16) as u8;
            let mut lane = self.write_head_lane();
            let mut next_lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };
            let mut i = 0;
            // Copy Bytes
            next_lane
                .as_mut_bytes()
                .copy_from_slice(&item.as_bytes()[i..(i + size_of::<B::Lane>())]);
            i += size_of::<B::Lane>();
            next_lane = next_lane.lane_rotate_right(inv_bit);
            self.buffer
                .set_lane_masked(lane, next_lane, B::Lane::lane_new_mask_l_len_l(inv_bit));

            // Get Buffer
            // Call f
            // Align Current Lane
            // Move remaining lanes

            todo!()
        };
        result
    }
}
impl<B1: Buffer, B2: Buffer> PartialEq<BitRingBuffer<B2>> for BitRingBuffer<B1> {
    /// Example:
    /// ```
    /// use bitaligned::bitringbuffer::*;
    ///
    /// let mut a = BitRingBuffer::<u32>::new();
    /// let mut b = BitRingBuffer::<u32>::new();
    ///
    /// a.push::<u16>(0x1234, 16).unwrap();
    /// b.push::<u16>(0xABCD, 13).unwrap();
    /// b.push::<u16>(0x1234, 16).unwrap();
    /// b.skip(13).unwrap();
    ///
    /// assert_eq!(a.pop::<u16>(16), b.pop::<u16>(16));
    /// ```
    fn eq(&self, other: &BitRingBuffer<B2>) -> bool {
        if self.len != other.len {
            return false;
        }

        struct InnerByteIterator<'a, BUFFER: Buffer> {
            lane: u8,
            byte: u8,
            buffer: &'a BUFFER,
        }
        impl<'a, BUFFER: Buffer> InnerByteIterator<'a, BUFFER> {
            pub(crate) fn new(buffer: &'a BUFFER) -> Self {
                Self {
                    lane: 0xFF,
                    byte: 0xFF,
                    buffer,
                }
            }
        }
        impl<'a, BUFFER: Buffer> Iterator for InnerByteIterator<'a, BUFFER> {
            type Item = u8;

            fn next(&mut self) -> Option<u8> {
                {
                    let lane = {
                        let byte = self.byte as usize + 1;
                        self.byte = (byte % size_of::<BUFFER::Lane>()) as u8;
                        byte / size_of::<BUFFER::Lane>()
                    };
                    self.lane = lane as u8;
                    lane >= (size_of::<BUFFER>() / size_of::<BUFFER::Lane>())
                }
                .then(|| self.buffer.get_lane(self.lane).as_bytes()[self.byte as usize])
            }
            fn count(self) -> usize {
                size_of::<BUFFER>()
            }
        }

        let len = self.len;
        let bytes = len / 8;
        let bits = len % 8;
        let a_aligned = self.is_aligned();
        let a_has_lanes = Self::HAS_LANES;
        let b_aligned = other.is_aligned();
        let b_has_lanes = BitRingBuffer::<B2>::HAS_LANES;

        fn eq_ref<A: Buffer, B: Buffer>(a: &A, b: &B, bytes: u16, mask: u8) -> bool {
            let mut iter = InnerByteIterator::new(a).zip(InnerByteIterator::new(b));

            (0..bytes).all(|_| iter.next().is_some_and(|(a, b)| a == b))
                && iter.next().is_some_and(|(a, b)| (a & mask) == (b & mask))
        }

        let mask: u8 = (1 << bits) - 1;
        match (a_aligned && a_has_lanes, b_aligned && b_has_lanes) {
            (true, true) => eq_ref(&self.buffer, &other.buffer, bytes, mask),
            (true, false) => eq_ref(
                &self.buffer,
                &unsafe { other.clone_into_aligned_unchecked() },
                bytes,
                mask,
            ),
            (false, true) => eq_ref(
                &unsafe { self.clone_into_aligned_unchecked() },
                &other.buffer,
                bytes,
                mask,
            ),
            (false, false) => unsafe {
                eq_ref(
                    &self.clone_into_aligned_unchecked(),
                    &other.clone_into_aligned_unchecked(),
                    bytes,
                    mask,
                )
            },
        }
    }
    fn ne(&self, other: &BitRingBuffer<B2>) -> bool {
        !(self == other)
    }
}

// Lane
pub trait Lane: Copy + FromBytes + IntoBytes + Immutable {
    fn lane_rotate_left(self, n: u8) -> Self;
    fn lane_rotate_right(self, n: u8) -> Self;
    fn lane_shift_left(self, n: u8) -> Self;
    fn lane_shift_right(self, n: u8) -> Self;

    fn lane_not(self) -> Self;
    fn lane_and(self, rhs: Self) -> Self;
    fn lane_or(self, rhs: Self) -> Self;
    fn lane_xor(self, rhs: Self) -> Self;

    /// Creates a lane with the bits set between the Xes: `..Xₙ..X₀`
    #[inline(always)]
    fn lane_new_mask_r_len_r(n: u8) -> Self {
        Self::new_zeroed().lane_not().lane_shift_left(n).lane_not()
    }
    /// Creates a lane with the bits set between the Xes: `X..Xₙ..₀`
    #[inline(always)]
    fn lane_new_mask_r_len_l(n: u8) -> Self {
        Self::new_zeroed().lane_not().lane_shift_left(n)
    }
    /// Creates a lane with the bits set between the Xes: `ₙ..₀X..X`
    #[inline(always)]
    fn lane_new_mask_l_len_r(n: u8) -> Self {
        Self::new_zeroed().lane_not().lane_shift_right(n)
    }
    /// Creates a lane with the bits set between the Xes: `Xₙ..X₀..`
    #[inline(always)]
    fn lane_new_mask_l_len_l(n: u8) -> Self {
        Self::new_zeroed().lane_not().lane_shift_right(n).lane_not()
    }
}

macro_rules! impl_lane_for_int {
    ($ty:ty) => {
        impl Lane for $ty {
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
            fn lane_not(self) -> $ty {
                !self
            }
            #[inline(always)]
            fn lane_and(self, rhs: $ty) -> $ty {
                self & rhs
            }
            #[inline(always)]
            fn lane_or(self, rhs: $ty) -> $ty {
                self | rhs
            }
            #[inline(always)]
            fn lane_xor(self, rhs: $ty) -> $ty {
                self ^ rhs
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

// Inner
pub trait Buffer: Sized + Clone {
    type Lane: Lane;

    fn get_lane(&self, lane: u8) -> Self::Lane;
    fn set_lane(&mut self, lane: u8, new: Self::Lane);
    /// Overwrites the lane with new, where the bits of mask are set
    /// Example:
    /// ```
    /// use bitaligned::bitringbuffer::*;
    ///
    /// let mut buffer: [u16; 2] = [0x1234, 0x5678];
    /// assert_eq!(buffer.get_lane(0), 0x1234);
    /// assert_eq!(buffer.get_lane(1), 0x5678);
    ///
    /// let a: u16 = 0xACCA;
    /// let b: u16 = 0xBAAB;
    ///
    /// buffer.set_lane_masked(0, a, 0xFF00);
    /// buffer.set_lane_masked(0, b, 0x00FF);
    /// let c: u16 = buffer.get_lane(0);
    /// assert_eq!(c, 0xACAB);
    ///
    /// buffer.set_lane_masked(1, c, 0);
    /// assert_eq!(buffer.get_lane(1), 0x5678);
    ///
    /// let d: u16 = 765;
    /// assert_eq!(d.bit_width(), 10);
    /// let mask_d = u16::lane_new_mask_r_len_r(10);
    /// buffer.set_lane_masked(1, mask_d, d);
    /// let mut e: u16 = buffer.get_lane(1) & mask_d;
    /// assert_eq!(e.trailing_ones(), 1);
    /// e >>= 2;
    /// assert_eq!(e.trailing_ones(), 6);
    /// e >>= 7;
    /// assert_eq!(e.trailing_ones(), 1);
    /// e >>= 1;
    /// assert_eq!(e, 0);
    /// ```
    #[inline(always)]
    fn set_lane_masked(&mut self, lane: u8, new: Self::Lane, mask: Self::Lane) {
        self.set_lane(
            lane,
            new.lane_xor(new.lane_xor(self.get_lane(lane)).lane_and(mask.lane_not())),
        );
    }

    fn rotate_bits_right(&mut self, n: u8);
    fn rotate_lanes_right(&mut self, n: u8);

    fn buffer_not(self) -> Self;
    fn buffer_and(self, rhs: Self) -> Self;
    fn buffer_or(self, rhs: Self) -> Self;
    fn buffer_xor(self, rhs: Self) -> Self;
}
impl<LANE: Lane> Buffer for LANE {
    type Lane = Self;

    #[inline(always)]
    fn get_lane(&self, _lane: u8) -> Self {
        *self
    }
    #[inline(always)]
    fn set_lane(&mut self, _lane: u8, value: LANE) {
        *self = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8) {
        *self = self.lane_rotate_right(n);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, _: u8) {}

    #[inline(always)]
    fn buffer_not(self) -> Self {
        self.lane_not()
    }
    #[inline(always)]
    fn buffer_and(self, rhs: Self) -> Self {
        self.lane_and(rhs)
    }
    #[inline(always)]
    fn buffer_or(self, rhs: Self) -> Self {
        self.lane_or(rhs)
    }
    #[inline(always)]
    fn buffer_xor(self, rhs: Self) -> Self {
        self.lane_xor(rhs)
    }
}
impl<LANE: Lane, const N: usize> Buffer for [LANE; N] {
    type Lane = LANE;

    #[inline(always)]
    fn get_lane(&self, lane: u8) -> LANE {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u8, value: LANE) {
        self[lane as usize] = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u8) {
        match N {
            0 => {}
            1 => self[0] = self[0].lane_rotate_right(n),
            2.. => {
                if n > 0 {
                    let end = self.len() - 1;
                    let inv_n = (size_of::<LANE>() * 8) as u8 - n;
                    let first = self[0].lane_shift_left(inv_n);
                    for i in 0..end {
                        self[i] = self[i]
                            .lane_shift_right(n)
                            .lane_or(self[i + 1].lane_shift_left(inv_n));
                    }
                    self[end] = self[end].lane_shift_right(n).lane_or(first);
                }
            }
        }
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, n: u8) {
        match N {
            0..=1 => {}
            2 => {
                if n % 2 != 0 {
                    self.swap(0, 1);
                }
            }
            3.. => {
                if n > 0 {
                    self.rotate_right(n as usize);
                }
            }
        }
    }

    #[inline(always)]
    fn buffer_not(self) -> Self {
        self.map(|lane| lane.lane_not())
    }
    #[inline(always)]
    fn buffer_and(mut self, rhs: Self) -> Self {
        self.iter_mut().zip(rhs).for_each(|(a, b)| {
            *a = a.buffer_and(b);
        });
        self
    }
    #[inline(always)]
    fn buffer_or(mut self, rhs: Self) -> Self {
        self.iter_mut().zip(rhs).for_each(|(a, b)| {
            *a = a.buffer_or(b);
        });
        self
    }
    #[inline(always)]
    fn buffer_xor(mut self, rhs: Self) -> Self {
        self.iter_mut().zip(rhs).for_each(|(a, b)| {
            *a = a.buffer_xor(b);
        });
        self
    }
}

#[test]
fn test() {
    let mut buff = BitRingBuffer::<[u32; 8]>::new();
    let a_1: u32 = 0b1101_0101_0101_0101;
    let a_2: u16 = 0b11_0011;
    let a_3: u32 = 0b111000111;
    let a_4: u128 = u128::MAX - 123456789012345678901234567890;

    buff.push(a_1, 32).unwrap();
    buff.push(a_2, 6).unwrap();
    buff.push(a_3, 9).unwrap();
    buff.push(a_4, 128).unwrap();

    let c_1 = buff.peek(32).unwrap();
    let b_1 = buff.pop(32).unwrap();
    let c_2 = buff.peek(6).unwrap();
    let b_2 = buff.pop(6).unwrap();
    let c_3 = buff.peek(9).unwrap();
    let b_3 = buff.pop(9).unwrap();
    let c_4 = buff.peek(128).unwrap();
    let b_4 = buff.pop(128).unwrap();

    assert_eq!(buff.read_len(), 0);

    assert_eq!(a_1, b_1);
    assert_eq!(a_2, b_2);
    assert_eq!(a_3, b_3);
    assert_eq!(a_4, b_4);

    assert_eq!(a_1, c_1);
    assert_eq!(a_2, c_2);
    assert_eq!(a_3, c_3);
    assert_eq!(a_4, c_4);
}
