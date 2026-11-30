use core::{
    fmt::Debug,
    mem::{MaybeUninit, forget, replace, swap},
};

use zerocopy::{FromBytes, FromZeros, Immutable, IntoBytes};

macro_rules! assert_bits {
    ($bits:expr) => {{
        let bits = $bits;
        assert!(bits != 0);
        assert!(bits <= 65535 /* u16::MAX */);
        assert!(bits.is_power_of_two());
        bits as u16
    }};
}
macro_rules! assert_lanes {
    (Self::$bits:ident / Self::$bits_per_lane:ident) => {{
        let lanes = Self::$bits / Self::$bits_per_lane;
        assert!(Self::$bits % Self::$bits_per_lane == 0);
        lanes
    }};
}

/// Creates a lane with the bits set between the Xes: `..Xₙ..X₀`
#[inline(always)]
fn lane_new_mask<L: Lane>(n: u16) -> L {
    lane_new_mask_rev::<L>(n).lane_not()
}
/// Creates a lane with the bits set between the Xes: `X..Xₙ..₀`
#[inline(always)]
fn lane_new_mask_rev<L: Lane>(n: u16) -> L {
    L::new_zeroed().lane_not().lane_shift_left(n)
}

const fn bits_sufficient_of<T>(n: u16) -> bool {
    n as usize <= size_of::<T>().saturating_mul(8)
}

// Buffer with head
#[derive(Clone, Debug)]
pub struct BitRingBuffer<B: Buffer> {
    len: u16,
    head: u16,
    buffer: B,
}
impl<B: Buffer> BitRingBuffer<B> {
    /// Amount of bits that the buffer can store
    pub const BITS: u16 = assert_bits!(size_of::<B>().saturating_mul(8));
    const BITS_PER_LANE: u16 = assert_bits!(size_of::<B::Lane>().saturating_mul(8));
    const LANES: u16 = assert_lanes!(Self::BITS / Self::BITS_PER_LANE);
    const HAS_LANES: bool = Self::BITS != Self::BITS_PER_LANE;

    // Safe wrapper functions for self
    // Get len
    /// Returns the number of bits that can currently be read
    pub const fn read_len(&self) -> u16 {
        let read_len = self.len;
        assert!(read_len <= Self::BITS);
        read_len
    }
    /// Returns the number of bits that can currently be written
    pub const fn write_len(&self) -> u16 {
        let write_len = Self::BITS.strict_sub(self.read_len());
        assert!(write_len <= Self::BITS);
        write_len
    }
    /// Returns if the buffer is empty
    pub const fn is_empty(&self) -> bool {
        self.read_len() == 0
    }
    /// Returns if the buffer is full
    pub const fn is_full(&self) -> bool {
        self.read_len() == Self::BITS
    }
    /// Returns if you can read n bits
    pub const fn can_read(&self, n: u16) -> bool {
        self.read_len() >= n
    }
    const fn can_read_into<Dest>(&self, n: u16) -> bool {
        self.can_read(n) && bits_sufficient_of::<Dest>(n)
    }
    /// Returns if you can write n bits
    pub const fn can_write(&self, n: u16) -> bool {
        self.write_len() >= n
    }
    const fn can_write_from<Src>(&self, n: u16) -> bool {
        self.can_write(n) && bits_sufficient_of::<Src>(n)
    }
    // Get head
    const fn read_head(&self) -> u16 {
        let read_head = self.head;
        assert!(read_head <= Self::BITS);
        read_head
    }
    const fn write_head(&self) -> u16 {
        let read_head = self.read_head();
        let read_len = self.read_len();
        let write_head = (read_head as u32 + read_len as u32) % Self::BITS as u32;
        assert!(write_head <= Self::BITS as u32);
        write_head as u16
    }
    const fn read_head_bit_lane(&self) -> (u16, u16) {
        let read_head = self.read_head();
        let read_head_bit = read_head % Self::BITS_PER_LANE;
        assert!(read_head_bit <= Self::BITS_PER_LANE);
        let read_head_lane = read_head / Self::BITS_PER_LANE;
        assert!(read_head_lane <= Self::LANES);
        assert!(Self::HAS_LANES || read_head_lane == 0);
        (read_head_bit, read_head_lane)
    }
    const fn write_head_bit_lane(&self) -> (u16, u16) {
        let write_head = self.write_head();
        let write_head_bit = write_head % Self::BITS_PER_LANE;
        assert!(write_head_bit <= Self::BITS_PER_LANE);
        let write_head_lane = write_head / Self::BITS_PER_LANE;
        assert!(write_head_lane <= Self::LANES);
        assert!(Self::HAS_LANES || write_head_lane == 0);
        (write_head_bit, write_head_lane)
    }
    const fn read_head_bit(&self) -> u16 {
        self.read_head_bit_lane().0
    }
    const fn read_head_lane(&self) -> u16 {
        self.read_head_bit_lane().1
    }
    const fn write_head_bit(&self) -> u16 {
        self.write_head_bit_lane().0
    }
    const fn write_head_lane(&self) -> u16 {
        self.write_head_bit_lane().1
    }
    // Set heads
    const fn rotate_heads_right(&mut self, n: u16) {
        assert!(self.head < Self::BITS);
        let result = self.head.wrapping_sub(n) % Self::BITS;
        #[cfg(all(test, feature = "run-extensive-tests"))]
        {
            let mut head = self.head;
            let mut n = n;
            while n > 0 {
                if head == 0 {
                    head = Self::BITS - 1;
                } else {
                    head -= 1;
                }
                n -= 1;
            }
            assert!(head == result);
        }
        self.head = result;
    }
    const fn rotate_heads_left(&mut self, n: u16) {
        assert!(self.head < Self::BITS);
        let result = self.head.wrapping_add(n) % Self::BITS;
        #[cfg(all(test, feature = "run-extensive-tests"))]
        {
            let mut head = self.head;
            let mut n = n;
            while n > 0 {
                if head == Self::BITS - 1 {
                    head = 0;
                } else {
                    head += 1;
                }
                n -= 1;
            }
            assert!(result == head);
        }
        self.head = result;
    }
    const fn advance_read_head(&mut self, n: u16) {
        assert!(self.can_read(n));
        self.rotate_heads_left(n);
        self.len = self.len.wrapping_sub(n);
        self.len %= Self::BITS;
    }
    const fn advance_write_head(&mut self, n: u16) {
        assert!(self.can_write(n));
        self.len = self.len.wrapping_add(n);
        self.len %= Self::BITS;
    }
    // Get alignment
    const fn is_read_n_aligned(&self, n: u16) -> bool {
        self.read_head() % n == 0
    }
    const fn is_read_aligned(&self) -> bool {
        self.is_read_n_aligned(Self::BITS)
    }
    const fn is_read_lane_aligned(&self) -> bool {
        self.is_read_n_aligned(Self::BITS_PER_LANE)
    }
    const fn is_write_n_aligned(&self, n: u16) -> bool {
        self.write_head() % n == 0
    }
    const fn is_write_aligned(&self) -> bool {
        self.is_write_n_aligned(Self::BITS)
    }
    const fn is_write_lane_aligned(&self) -> bool {
        self.is_write_n_aligned(Self::BITS_PER_LANE)
    }
    // Set alignment
    fn align_lane_read(&mut self) {
        if !self.is_read_lane_aligned() {
            self.buffer.rotate_bits_right(self.read_head_bit());
            self.rotate_heads_right(self.read_head_bit());
        }
        assert!(self.is_read_lane_aligned());
        assert!(self.read_head_bit() == 0);
    }
    fn align_read(&mut self) {
        if self.read_head_bit() != 0 {
            self.buffer.rotate_bits_right(self.read_head_bit());
        }
        if self.read_head_lane() != 0 {
            self.buffer.rotate_lanes_right(self.read_head_lane());
        }
        self.head = 0;
        assert!(self.is_read_aligned());
        assert!(self.read_head() == 0);
    }
    fn align_lane_write(&mut self) {
        if !self.is_write_lane_aligned() {
            self.buffer.rotate_bits_right(self.write_head_bit());
            self.rotate_heads_right(self.write_head_bit());
        }
        assert!(self.is_write_lane_aligned());
        assert!(self.write_head_bit() == 0);
    }
    fn align_write(&mut self) {
        if self.write_head_bit() != 0 {
            self.buffer.rotate_bits_right(self.write_head_bit());
        }
        if self.write_head_lane() != 0 {
            self.buffer.rotate_lanes_right(self.write_head_lane());
        }
        self.head = Self::BITS - self.read_len();
        assert!(self.is_write_aligned());
        assert!(self.write_head() == 0);
    }
    // Buffer
    fn read_lane(&mut self) -> B::Lane {
        assert!(Self::HAS_LANES);
        assert!(self.can_read(Self::BITS_PER_LANE));
        assert!(self.read_head_lane() < Self::LANES);
        self.align_lane_read();
        assert!(self.read_head_bit() == 0);
        let lane = self.buffer.get_lane(self.read_head_lane());
        self.advance_read_head(Self::BITS_PER_LANE);
        lane
    }
    fn read_lane_immutable(&self, lane: &mut u16) -> B::Lane {
        assert!(Self::HAS_LANES);
        assert!(self.can_read(Self::BITS_PER_LANE));
        assert!(*lane < Self::LANES);
        if self.read_head_bit() == 0 {
            let current_lane = self.buffer.get_lane(*lane);
            *lane = lane.wrapping_add(1);
            *lane %= Self::LANES;
            current_lane
        } else {
            let mut current_lane = self
                .buffer
                .get_lane(*lane)
                .lane_shift_right(self.read_head_bit());
            *lane += 1;
            *lane %= Self::LANES;
            current_lane = current_lane.lane_or(
                self.buffer
                    .get_lane(*lane)
                    .lane_shift_left(self.read_head_bit()),
            );
            current_lane
        }
    }
    fn read_bits(&mut self, n: u16) -> B::Lane {
        assert!(self.can_read(n));
        assert!(n <= Self::BITS_PER_LANE);
        assert!(n > 0);
        if Self::HAS_LANES {
            self.align_lane_read();
            assert!(self.read_head_bit() == 0);
            let lane = self.buffer.get_lane(self.read_head_lane());
            self.advance_read_head(n);
            lane.lane_and(lane_new_mask(n))
        } else {
            let mut lane = self.buffer.get_lane(self.read_head_lane());
            lane = lane.lane_rotate_right(self.read_head_bit());
            self.advance_read_head(n);
            lane.lane_and(lane_new_mask(n))
        }
    }
    fn read_bits_immutable(&self, mut lane: u16, n: u16) -> B::Lane {
        assert!(self.can_read(n));
        assert!(n <= Self::BITS_PER_LANE);
        assert!(n < Self::LANES);
        assert!(n > 0);
        if Self::HAS_LANES {
            if self.read_head_bit() as u32 + n as u32 <= Self::BITS_PER_LANE as u32 {
                self.buffer
                    .get_lane(lane)
                    .lane_rotate_right(self.read_head_bit())
                    .lane_and(lane_new_mask(n))
            } else {
                self.read_lane_immutable(&mut lane)
                    .lane_and(lane_new_mask(n))
            }
        } else {
            self.buffer
                .get_lane(lane)
                .lane_rotate_right(self.read_head_bit())
                .lane_and(lane_new_mask(n))
        }
    }
    fn read_bit(&mut self) -> bool {
        assert!(!self.is_empty());
        let lane = self.buffer.get_lane(self.read_head_lane());
        let bit_mask = lane_new_mask::<B::Lane>(1).lane_rotate_left(self.read_head_bit());
        let bit = lane.lane_and(bit_mask) != B::Lane::new_zeroed();
        self.advance_read_head(1);
        bit
    }
    fn read_bit_immutable(&self) -> bool {
        assert!(!self.is_empty());
        let lane = self.buffer.get_lane(self.read_head_lane());
        let bit_mask = lane_new_mask::<B::Lane>(1).lane_rotate_left(self.read_head_bit());
        lane.lane_and(bit_mask) != B::Lane::new_zeroed()
    }
    fn write_lane(&mut self, new_lane: B::Lane) {
        assert!(Self::HAS_LANES);
        assert!(self.can_write(Self::BITS_PER_LANE));
        assert!(self.write_head_lane() < Self::LANES);
        self.align_write();
        assert!(self.write_head_bit() == 0);
        self.buffer.set_lane(self.write_head_lane(), new_lane);
        self.advance_write_head(Self::BITS_PER_LANE);
    }
    fn write_bits(&mut self, n: u16, bits: B::Lane) {
        assert!(self.can_write(n));
        assert!(n <= Self::BITS_PER_LANE);
        self.align_lane_write();
        assert!(self.write_head_bit() == 0);
        self.buffer
            .set_lane_masked(self.write_head_lane(), bits, lane_new_mask(n));
        self.advance_write_head(n);
    }
    fn write_bit(&mut self, bit: bool) {
        assert!(!self.is_full());
        let mask = lane_new_mask::<B::Lane>(1).lane_rotate_left(self.write_head_bit());
        let lane = match bit {
            true => mask,
            false => B::Lane::new_zeroed(),
        };
        self.buffer
            .set_lane_masked(self.write_head_lane(), lane, mask);
        self.advance_write_head(1);
    }
    fn get_aligned_buffer(self) -> AlignedBuffer<B> {
        assert!(self.is_full());
        assert!(self.is_read_aligned());
        AlignedBuffer {
            buffer: self.buffer,
        }
    }
    const fn get_aligned_buffer_ref(&self) -> &AlignedBuffer<B> {
        assert!(self.is_full());
        assert!(self.is_read_aligned());
        assert!(size_of::<B>() == size_of::<AlignedBuffer<B>>());
        let buffer: *const B = &self.buffer;
        let aligned = buffer as *const AlignedBuffer<B>;
        assert!(!aligned.is_null());
        unsafe { aligned.as_ref_unchecked() }
    }
    const fn get_aligned_buffer_mut(&mut self) -> &mut AlignedBuffer<B> {
        assert!(self.is_full());
        assert!(self.is_read_aligned());
        assert!(size_of::<B>() == size_of::<AlignedBuffer<B>>());
        let buffer: *mut B = &mut self.buffer;
        let aligned = buffer as *mut AlignedBuffer<B>;
        assert!(!aligned.is_null());
        unsafe { aligned.as_mut_unchecked() }
    }
    const fn take_aligned_buffer(&mut self) -> AlignedBuffer<B> {
        assert!(self.is_full());
        assert!(self.is_read_aligned());
        self.len = 0;
        assert!(self.is_empty());
        AlignedBuffer {
            buffer: replace(&mut self.buffer, unsafe {
                MaybeUninit::uninit().assume_init()
            }),
        }
    }
    // Init
    #[allow(invalid_value)]
    const fn new_uninit() -> Self {
        unsafe { MaybeUninit::uninit().assume_init() }
    }
    const fn as_empty(mut self) -> Self {
        self.len = 0;
        assert!(self.is_empty());
        self
    }
    const fn as_full_aligned(mut self) -> Self {
        self.len = Self::BITS;
        self.head = 0;
        assert!(self.is_full());
        assert!(self.is_read_aligned());
        assert!(self.is_write_aligned());
        self
    }

    // From
    /// Creates a new empty instance
    pub const fn new() -> Self {
        Self::new_uninit().as_empty()
    }
    /// Creates a new full instance, from an aligned buffer
    pub const fn from_aligned(mut aligned: AlignedBuffer<B>) -> Self {
        let mut new = Self::new_uninit().as_full_aligned();
        let uninit_buffer = new.get_aligned_buffer_mut();
        // Swap
        swap(uninit_buffer, &mut aligned);
        let _ = uninit_buffer;
        let uninit_buffer = aligned;
        // Buffer of new is uninitialized, so there is no reason to drop it
        forget(uninit_buffer);
        new
    }
    // Into
    /// Resets the read length of the buffer to 0
    pub fn clear(&mut self) {
        *self = Self::new();
    }
    /// Discarding the length and alignment data, if the buffer is full
    pub fn into_aligned(mut self) -> Option<AlignedBuffer<B>> {
        self.is_full().then(|| {
            self.align_read();
            self.get_aligned_buffer()
        })
    }
    /// Clones self and then returns the aligned state of that clone, if the buffer is full
    pub fn clone_into_aligned(&self) -> Option<AlignedBuffer<B>> {
        self.is_full().then(|| {
            let mut clone = self.clone();
            clone.align_read();
            clone.get_aligned_buffer()
        })
    }
    /// Alignes the buffer in place and returns a reference to it, if the buffer is full
    pub fn as_aligned_ref(&mut self) -> Option<&AlignedBuffer<B>> {
        self.is_full().then(|| {
            self.align_read();
            self.get_aligned_buffer_ref()
        })
    }
    /// Alignes the buffer in place and returns a mutable reference to it, if the buffer is full
    pub fn as_aligned_mut(&mut self) -> Option<&mut AlignedBuffer<B>> {
        self.is_full().then(|| {
            self.align_read();
            self.get_aligned_buffer_mut()
        })
    }

    /// Reads one bit and advances the read head position by one bit, if the buffer is not empty
    pub fn pop_bit(&mut self) -> Option<bool> {
        (!self.is_empty()).then(|| self.read_bit())
    }
    pub fn pop<T: Immutable + FromBytes + IntoBytes>(&mut self, n: u16) -> Option<T> {
        #[cfg(all(test, feature = "run-extensive-tests"))]
        let reference = {
            let mut result = T::new_zeroed();
            let mut clone = self.clone();
            let mut iter = BitsToBytesIterator::new(result.as_mut_bytes());
            (0..n)
                .try_for_each(|_| clone.pop_bit().map(|bit| iter.write_next(bit)))
                .map(|_| result)
        };

        let result = self.can_read_into::<T>(n).then(|| {
            let mut result = T::new_zeroed();
            if n > 0 {
                let mut i = 0;
                let mut n = n;
                while n > Self::BITS_PER_LANE {
                    result.as_mut_bytes()[i..(i + size_of::<B::Lane>())]
                        .copy_from_slice(self.read_lane().as_bytes());
                    i += size_of::<B::Lane>();
                    n -= Self::BITS_PER_LANE;
                }

                let lane = self.read_bits(n);
                let final_len = size_of::<B::Lane>().min(size_of::<T>() - i);
                result.as_mut_bytes()[i..].copy_from_slice(&lane.as_bytes()[..final_len]);
            }
            result
        });

        #[cfg(all(test, feature = "run-extensive-tests"))]
        assert!(match (&result, reference) {
            (None, None) => true,
            (Some(result), Some(reference)) => result.as_bytes().iter().eq(reference.as_bytes()),
            _ => false,
        });

        result
    }
    /// Reads one bit, while not advancing the read head position, if the buffer is not empty
    pub fn peek_bit(&self) -> Option<bool> {
        (!self.is_empty()).then(|| self.read_bit_immutable())
    }
    pub fn peek<T: Immutable + FromBytes + IntoBytes>(&self, n: u16) -> Option<T> {
        #[cfg(all(test, feature = "run-extensive-tests"))]
        let reference: Option<T> = self.clone().pop(n);

        let result = (self.can_read_into::<T>(n)).then(|| {
            let mut result = T::new_zeroed();
            if n > 0 {
                let mut i = 0;
                let mut l = self.read_head_lane();
                while n > Self::BITS_PER_LANE {
                    result.as_mut_bytes()[i..(i + size_of::<B::Lane>())]
                        .copy_from_slice(self.read_lane_immutable(&mut l).as_bytes());
                    i += size_of::<B::Lane>();
                }

                let lane = self.read_bits_immutable(l, n % Self::BITS_PER_LANE);
                let final_len = size_of::<B::Lane>().min(size_of::<T>());
                result.as_mut_bytes()[i..].copy_from_slice(&lane.as_bytes()[..final_len]);
            }
            result
        });

        #[cfg(all(test, feature = "run-extensive-tests"))]
        assert!(match (&result, reference) {
            (None, None) => true,
            (Some(result), Some(reference)) => result.as_bytes().iter().eq(reference.as_bytes()),
            _ => false,
        });

        result
    }
    /// Advances the read head position by one bit, without reading it, if the buffer is not empty
    pub fn skip_bit(&mut self) -> Option<()> {
        (!self.is_empty()).then(|| self.advance_read_head(1))
    }
    pub fn skip(&mut self, n: u16) -> Option<()> {
        self.can_read(n).then(|| self.advance_read_head(n))
    }
    pub fn unbounded_skip(&mut self, n: u16) {
        if self.read_len() <= n {
            self.clear();
        } else {
            self.advance_read_head(n);
        }
    }
    /// Writes a bit to the buffer, if it is not full
    pub fn push_bit(&mut self, bit: bool) -> Option<()> {
        (!self.is_full()).then(|| self.write_bit(bit))
    }
    pub fn push<T: Immutable + IntoBytes>(&mut self, val: T, n: u16) -> Option<()> {
        #[cfg(all(test, feature = "run-extensive-tests"))]
        let reference = {
            let mut clone = self.clone();
            let mut iter = BytesToBitsIterator::new(val.as_bytes());
            (0..n)
                .try_for_each(|_| clone.push_bit(iter.read_next()))
                .map(|_| clone)
        };

        let result = self.can_write_from::<T>(n).then(|| {
            if n > 0 {
                let mut n = n;
                let mut i = 0;
                while n > Self::BITS_PER_LANE {
                    {
                        let mut lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                        lane.as_mut_bytes()
                            .copy_from_slice(&val.as_bytes()[i..(i + size_of::<B::Lane>())]);
                        self.write_lane(lane);
                    }
                    i += size_of::<B::Lane>();
                    n -= Self::BITS_PER_LANE;
                }

                let mut lane: B::Lane = unsafe { MaybeUninit::uninit().assume_init() };
                let final_len = size_of::<B::Lane>().min(size_of::<T>());
                lane.as_mut_bytes()[..final_len]
                    .copy_from_slice(&val.as_bytes()[i..(i + final_len)]);
                self.write_bits(n, lane);
            }
        });

        #[cfg(all(test, feature = "run-extensive-tests"))]
        assert_bitwise_eq(result.map(|_| self.clone()), reference);

        result
    }
    /// Tries to pop a bit, refilling the buffer from an aligned state if it is empty bevore popping
    pub fn pop_bit_then<F: FnOnce() -> Option<AlignedBuffer<B>>>(&mut self, f: F) -> Option<bool> {
        self.is_empty()
            .then(|| {
                f().map(|aligned| *self = Self::from_aligned(aligned))
                    .is_some()
            })
            .unwrap_or(true)
            .then(|| self.read_bit())
    }
    pub fn pop_then<
        T: Immutable + FromBytes + IntoBytes,
        F: FnOnce() -> Option<AlignedBuffer<B>>,
    >(
        &mut self,
        n: u16,
        f: F,
    ) -> Option<T> {
        todo!()
    }
    /// Tries to push a bit, emptying the buffer in the aligned state into f bevore pushing, if the buffer is full
    pub fn push_bit_then<O, F: FnOnce(AlignedBuffer<B>) -> Option<()>>(
        &mut self,
        bit: bool,
        f: F,
    ) -> Option<()> {
        self.is_full()
            .then(|| f(self.take_aligned_buffer()).is_some())
            .unwrap_or(true)
            .then(|| self.write_bit(bit))
    }
    pub fn push_then<
        T: Immutable + FromBytes + IntoBytes,
        O,
        F: FnOnce(AlignedBuffer<B>) -> Option<O>,
    >(
        &mut self,
        val: T,
        n: u16,
        f: F,
    ) -> Option<O> {
        todo!()
    }
}

#[cfg(all(test, feature = "run-extensive-tests"))]
struct BitsToBytesIterator<'a> {
    bytes: &'a mut [u8],
    i: u16,
}
#[cfg(all(test, feature = "run-extensive-tests"))]
impl<'a> BitsToBytesIterator<'a> {
    fn new(bytes: &'a mut [u8]) -> Self {
        Self { bytes, i: 0 }
    }
    fn write_next(&mut self, bit: bool) {
        self.bytes[(self.i / 8) as usize] |= if bit { 1 } else { 0 } << (self.i % 8);
        self.i += 1;
    }
}
#[cfg(all(test, feature = "run-extensive-tests"))]
struct BytesToBitsIterator<'a> {
    bytes: &'a [u8],
    i: u16,
}
#[cfg(all(test, feature = "run-extensive-tests"))]
impl<'a> BytesToBitsIterator<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, i: 0 }
    }

    fn read_next(&mut self) -> bool {
        let bit = self.bytes[(self.i / 8) as usize] & (1 << (self.i % 8)) as u8 != 0;
        self.i += 1;
        bit
    }
}
#[cfg(all(test, feature = "run-extensive-tests"))]
fn assert_bitwise_eq<B: Buffer>(
    result: Option<BitRingBuffer<B>>,
    reference: Option<BitRingBuffer<B>>,
) {
    match (result, reference) {
        (Some(mut result), Some(mut reference)) => {
            let len = {
                let len_result = result.read_len();
                let len_reference = reference.read_len();
                if len_result == len_reference {
                    len_result
                } else {
                    panic!(
                        "bitwise eq assertion failed: len of result ({}) is not equal to len of reference ({})",
                        len_result, len_reference
                    )
                }
            };

            for i in 0..len {
                if let (Some(result), Some(reference)) = (result.pop_bit(), reference.pop_bit()) {
                    if result != reference {
                        panic!(
                            "bitwise eq assertion failed at bit {}: result was '{}', while reference was '{}'.",
                            i, result as u8, reference as u8
                        );
                    }
                } else {
                    panic!("The length was different to the amount of bits that can be read.");
                }
            }
        }
        (Some(result), None) => panic!(
            "bitwise eq assertion failed: 'result' returned Some({:?}), while reference returned None.",
            result
        ),
        (None, Some(reference)) => panic!(
            "bitwise eq assertion failed: 'result' returned None, while reference returned Some({:?}).",
            reference
        ),
        (None, None) => { /* Success */ }
    }
}

// Lane
pub trait Lane: Debug + Copy + PartialEq + FromBytes + IntoBytes + Immutable {
    fn lane_rotate_left(self, n: u16) -> Self;
    fn lane_rotate_right(self, n: u16) -> Self;
    fn lane_shift_left(self, n: u16) -> Self;
    fn lane_shift_right(self, n: u16) -> Self;

    fn lane_not(self) -> Self;
    fn lane_and(self, rhs: Self) -> Self;
    fn lane_or(self, rhs: Self) -> Self;
    fn lane_xor(self, rhs: Self) -> Self;
}

macro_rules! impl_lane_for_int {
    ($ty:ty) => {
        impl Lane for $ty {
            #[inline(always)]
            fn lane_rotate_left(self, n: u16) -> $ty {
                self.rotate_left(n as u32)
            }
            #[inline(always)]
            fn lane_rotate_right(self, n: u16) -> $ty {
                self.rotate_right(n as u32)
            }
            #[inline(always)]
            fn lane_shift_left(self, n: u16) -> $ty {
                self.unbounded_shl(n as u32)
            }
            #[inline(always)]
            fn lane_shift_right(self, n: u16) -> $ty {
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

// Raw Buffer
pub trait Buffer: Debug + Clone {
    type Lane: Lane;

    fn get_lane(&self, lane: u16) -> Self::Lane;
    fn set_lane(&mut self, lane: u16, new: Self::Lane);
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
    fn set_lane_masked(&mut self, lane: u16, new: Self::Lane, mask: Self::Lane) {
        assert!(mask == mask.lane_not().lane_not());
        self.set_lane(
            lane,
            new.lane_xor(new.lane_xor(self.get_lane(lane)).lane_and(mask.lane_not())),
        );
    }

    fn rotate_bits_right(&mut self, n: u16);
    fn rotate_lanes_right(&mut self, n: u16);

    fn buffer_not(self) -> Self;
    fn buffer_and(self, rhs: Self) -> Self;
    fn buffer_or(self, rhs: Self) -> Self;
    fn buffer_xor(self, rhs: Self) -> Self;
}
impl<LANE: Lane> Buffer for LANE {
    type Lane = Self;

    #[inline(always)]
    fn get_lane(&self, _lane: u16) -> Self {
        *self
    }
    #[inline(always)]
    fn set_lane(&mut self, _lane: u16, value: LANE) {
        *self = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u16) {
        *self = self.lane_rotate_right(n);
    }
    #[inline(always)]
    fn rotate_lanes_right(&mut self, _: u16) {}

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
    fn get_lane(&self, lane: u16) -> LANE {
        self[lane as usize]
    }
    #[inline(always)]
    fn set_lane(&mut self, lane: u16, value: LANE) {
        self[lane as usize] = value;
    }

    #[inline(always)]
    fn rotate_bits_right(&mut self, n: u16) {
        match N {
            0 => {}
            1 => self[0] = self[0].lane_rotate_right(n),
            2.. => {
                if n > 0 {
                    let end = self.len() - 1;
                    let inv_n = (size_of::<LANE>() * 8) as u16 - n;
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
    fn rotate_lanes_right(&mut self, n: u16) {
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

// Aligned wrapper for raw buffer
pub struct AlignedBuffer<B: Buffer> {
    buffer: B,
}
impl<B: Buffer> PartialEq for AlignedBuffer<B> {
    fn eq(&self, other: &Self) -> bool {
        let lanes = (size_of::<B>() / size_of::<B::Lane>()) as u16;
        (0..lanes).all(|lane| self.buffer.get_lane(lane) == other.buffer.get_lane(lane))
    }
    fn ne(&self, other: &Self) -> bool {
        !(self == other)
    }
}

#[test]
fn test() {
    let (a_1, a_len) = (69, 10);
    let b_1 = true;
    let (c_1, c_len) = (u128::MAX - 1234567890, 128);

    let mut buff = BitRingBuffer::<[u64; 8]>::new();
    buff.push(a_1, a_len).expect("a_1");
    buff.push_bit(b_1).expect("b_1");
    buff.push(c_1, c_len).expect("c_1");

    let a_2 = buff.pop(a_len).expect("a_2");
    let b_2 = buff.pop_bit().expect("b_2");
    let c_2 = buff.pop(c_len).expect("c_2");

    assert!(buff.is_empty());

    assert_eq!(a_1, a_2);
    assert_eq!(b_1, b_2);
    assert_eq!(c_1, c_2);
}
