use anysize::{BitsU8, BitsU16, BitsU32, BitsUSize};
use bounded_integer::{BoundedU8, BoundedU16, BoundedUsize};

pub trait BitQueueHead<Queue: BitQueue + ?Sized>: Into<u32> {
    fn get_aligned(self) -> Self;
    fn get_bit(self) -> Self;

    fn add(self, rhs: Self) -> Self;
}

pub trait BitQueue {
    type Head: BitQueueHead<Self>;

    const BUFFER_SIZE_LOG2: BoundedU8<
        { BitsU8::of::<usize>().div(16).get() },
        { BitsU8::of::<usize>().div(2).get() },
    >;
    const BUFFER_SIZE: BoundedUsize<
        { 1 << BitsUSize::of::<usize>().div(16).get() },
        { 1 << BitsUSize::of::<usize>().div(2).get() },
    > = unsafe { BoundedUsize::new_unchecked(1 << Self::BUFFER_SIZE_LOG2.get()) };

    const BUFFER_ALIGN_LOG2: BoundedU8<0, 12>;
    const BUFFER_ALIGN: BoundedU16<1, { 1 << 12 }> =
        unsafe { BoundedU16::new_unchecked(1 << Self::BUFFER_ALIGN_LOG2.get()) };

    // Align
    fn align_push(&mut self, align_log2: BitsU8);
    fn align_pull(&mut self, align_log2: BitsU8);

    // Get Head
    #[must_use]
    fn pull_head(&self) -> Self::Head;
    #[must_use]
    fn push_head(&self) -> Self::Head;

    // Get Lengths
    #[must_use]
    fn len(&self) -> BitsU32 {
        self.push_head()
            .into()
            .wrapping_sub(self.pull_head().into())
            .into()
    }
    #[must_use]
    fn empty_len(&self) -> BitsU32 {
        self.pull_head()
            .into()
            .wrapping_sub(self.push_head().into())
            .into()
    }

    // Move Head
    fn move_pull_head(&mut self, amount: BitsU32);
    fn move_push_head(&mut self, amount: BitsU32);
    fn move_heads(&mut self, amount: BitsU32) {
        self.move_pull_head(amount);
        self.move_push_head(amount);
    }

    // Rotate Bits
    fn rotate_bits(&mut self, amount: BitsU16);

    // Push / Pull
    unsafe fn push<T>(&mut self, bits: T, len: BitsU16);
    fn try_push<T>(&mut self, bits: &T, len: BitsU16) -> bool {
        if self.empty_len() >= len.as_u32() {
            unsafe {
                self.push(bits, len);
            }
            true
        } else {
            false
        }
    }
    unsafe fn push_aligned<T>(&mut self, bits: T);
    fn try_push_aligned<T>(&mut self, bits: &T) -> bool {
        if self.empty_len() >= BitsU32::new(Self::BUFFER_ALIGN.get() as u32) {
            unsafe {
                self.push_aligned(bits);
            }
            true
        } else {
            false
        }
    }
    unsafe fn pull<T>(&mut self, len: BitsU16) -> T;
    fn try_pull<T>(&mut self, len: BitsU16) -> Option<T> {
        if self.len() >= len.as_u32() {
            Some(unsafe { self.pull(len) })
        } else {
            None
        }
    }
    unsafe fn pull_aligned<T>(&mut self) -> T;
    fn try_pull_aligned<T>(&mut self) -> Option<T> {
        if self.len() >= BitsU32::new(Self::BUFFER_ALIGN.get() as u32) {
            Some(unsafe { self.pull_aligned() })
        } else {
            None
        }
    }
}
