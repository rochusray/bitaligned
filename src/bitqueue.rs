use anysize::{BitsU8, BitsU16, BitsU32};
use bounded_integer::{BoundedU8, BoundedU16, BoundedUsize};

pub trait BitQueueHead<Queue: BitQueue + ?Sized>: Into<u32> {
    #[must_use]
    fn get_aligned(self) -> Self;
    #[must_use]
    fn get_bit(self) -> Self;

    #[must_use]
    fn add(self, rhs: Self) -> Self;

    #[must_use]
    fn is_n_aligned(self, log2_n: u8) -> bool {}
    #[must_use]
    #[inline]
    fn is_4_aligned(self) -> bool {
        self.is_n_aligned(2)
    }
    #[must_use]
    #[inline]
    fn is_8_aligned(self) -> bool {
        self.is_n_aligned(3)
    }
    #[must_use]
    #[inline]
    fn is_16_aligned(self) -> bool {
        self.is_n_aligned(4)
    }
    #[must_use]
    #[inline]
    fn is_32_aligned(self) -> bool {
        self.is_n_aligned(5)
    }
    #[must_use]
    #[inline]
    fn is_64_aligned(self) -> bool {
        self.is_n_aligned(6)
    }
    #[must_use]
    #[inline]
    fn is_128_aligned(self) -> bool {
        self.is_n_aligned(7)
    }
    #[must_use]
    #[inline]
    fn is_256_aligned(self) -> bool {
        self.is_n_aligned(8)
    }
    #[must_use]
    #[inline]
    fn is_512_aligned(self) -> bool {
        self.is_n_aligned(9)
    }
    #[must_use]
    #[inline]
    fn is_1024_aligned(self) -> bool {
        self.is_n_aligned(10)
    }
    #[must_use]
    #[inline]
    fn is_2048_aligned(self) -> bool {
        self.is_n_aligned(11)
    }
    #[must_use]
    #[inline]
    fn is_4096_aligned(self) -> bool {
        self.is_n_aligned(12)
    }
}

pub trait BitQueue {
    type Head: BitQueueHead<Self>;

    const BUFFER_SIZE_LOG2: BoundedU8<2, 16>;
    const BUFFER_SIZE: BoundedUsize<{ 1 << 2 }, { 1 << 16 }> =
        unsafe { BoundedUsize::new_unchecked(1 << Self::BUFFER_SIZE_LOG2.get()) };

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

    // Read / Write
    /// Safety: Might result in undefined behavior, if you try to push n > empty_len
    unsafe fn push<T>(&mut self, bits: T, n: BitsU16);
    fn try_push<T>(&mut self, bits: &T, n: BitsU16) -> bool {
        if self.empty_len() >= n.as_u32() {
            unsafe {
                self.push(bits, n);
            }
            true
        } else {
            false
        }
    }
    /// Safety: Might result in undefined behavior, if you try to push BUFFER_ALIGN > empty_len
    unsafe fn push_aligned<T>(&mut self, bits: T) {
        unsafe {
            self.push(bits, Self::BUFFER_ALIGN.get().into());
        }
    }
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
    /// Safety: Might result in undefined behavior, if you try to pull n > len
    unsafe fn pull<T>(&mut self, n: BitsU16) -> T;
    fn try_pull<T>(&mut self, n: BitsU16) -> Option<T> {
        if self.len() >= n.as_u32() {
            Some(unsafe { self.pull(n) })
        } else {
            None
        }
    }
    /// Safety: Might result in undefined behavior, if you try to pull BUFFER_ALIGN > empty_len
    unsafe fn pull_aligned<T>(&mut self) -> T {
        unsafe { self.pull(Self::BUFFER_ALIGN.get().into()) }
    }
    fn try_pull_aligned<T>(&mut self) -> Option<T> {
        if self.len() >= BitsU32::new(Self::BUFFER_ALIGN.get() as u32) {
            Some(unsafe { self.pull_aligned() })
        } else {
            None
        }
    }
    /// Safety: Might return uninitialized bits, if you try to seek n > len
    unsafe fn seek<T>(&mut self, n: BitsU16) -> T;
    fn try_seek<T>(&mut self, n: BitsU16) -> Option<T> {
        if self.len() >= n.as_u32() {
            Some(unsafe { self.seek(n) })
        } else {
            None
        }
    }
    /// Safety: Might return uninitialized bits, if you try to seek BUFFER_ALIGN > len
    unsafe fn seek_aligned<T>(&mut self) -> T {
        unsafe { self.seek(Self::BUFFER_ALIGN.get().into()) }
    }
    fn try_seek_aligned<T>(&mut self) -> Option<T> {
        if self.len() >= BitsU32::new(Self::BUFFER_ALIGN.get() as u32) {
            Some(unsafe { self.seek_aligned() })
        } else {
            None
        }
    }

    // AES
    /// Perform an in-place aes-128 encryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn encrypt_aes_128(&mut self, key: u128);
    /// Perform an in-place aes-256 encryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn encrypt_aes_256(&mut self, key: [u128; 2]);
    /// Perform an in-place aes-128 decryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn decrypt_aes_128(&mut self, key: u128);
    /// Perform an in-place aes-256 decryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn decrypt_aes_256(&mut self, key: [u128; 2]);
}
