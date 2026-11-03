use anysize::{BitsU8, BitsU16, BitsU32};
use bounded_integer::{BoundedU8, BoundedU16, BoundedU32};

pub trait BitQueueHead<Queue: BitQueue + ?Sized>: Copy + Into<BitsU32> {
    #[must_use]
    fn get_aligned(self) -> Self;
    #[must_use]
    fn get_subaligned(self) -> Self;

    #[must_use]
    fn move_head(self, amount: impl Into<u16> + Into<u32>) -> Self;

    #[must_use]
    fn is_n_aligned(self, log2_n: u8) -> bool;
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

pub trait BitQueue: Clone {
    type Head: BitQueueHead<Self>;
    type AES128Key;
    type AES256Key;

    const SIZE_LOG2: BoundedU8<2, 16>;
    const SIZE: BoundedU32<{ 1 << 2 }, { 1 << 16 }> =
        unsafe { BoundedU32::new_unchecked(1 << Self::SIZE_LOG2.get()) };

    const ALIGN_LOG2: BoundedU8<0, 12>;
    const ALIGN: BoundedU16<1, { 1 << 12 }> =
        unsafe { BoundedU16::new_unchecked(1 << Self::ALIGN_LOG2.get()) };

    // Align
    fn align_push(&mut self, align_log2: BitsU8);
    fn align_pull(&mut self, align_log2: BitsU8);

    // Get Head
    #[must_use]
    fn pull_head(&self) -> Self::Head;
    #[must_use]
    fn pull_head_mut(&mut self) -> &mut Self::Head;
    #[must_use]
    fn push_head(&self) -> Self::Head;
    #[must_use]
    fn push_head_mut(&mut self) -> &mut Self::Head;

    // Get Lengths
    #[must_use]
    fn len(&self) -> BitsU32 {
        self.push_head()
            .into()
            .get()
            .wrapping_sub(self.pull_head().into().get())
            .into()
    }
    #[must_use]
    fn empty_len(&self) -> BitsU32 {
        self.pull_head()
            .into()
            .get()
            .wrapping_sub(self.push_head().into().get())
            .into()
    }

    // Move
    /// Safety: May result in undefined behavior, if amount > empty_len
    unsafe fn move_push_head(&mut self, amount: impl Into<u16> + Into<u32>) {
        let head = self.push_head_mut();
        *head = head.move_head(amount);
    }
    /// Safety: May result in undefined behavior, if amount > len
    unsafe fn move_pull_head(&mut self, amount: impl Into<u16> + Into<u32>) {
        let head = self.pull_head_mut();
        *head = head.move_head(amount);
    }
    fn move_heads(&mut self, amount: impl Into<u16> + Into<u32> + Copy) {
        // Safety: Heads can't overtake each other, since there moved the same amount
        unsafe {
            self.move_push_head(amount);
            self.move_pull_head(amount);
        }
    }

    // Safety: May result in undefined behavior, if amount >= LANE_SIZE
    unsafe fn move_bits(&mut self, amount: BitsU16);
    // Safety: May result in undefined behavior, if amount >= LANE_SIZE
    unsafe fn move_bits_with_heads(&mut self, amount: BitsU16) {
        unsafe {
            self.move_bits(amount);
        }
        self.move_heads(amount.get());
    }
    // Safety: May result in undefined behavior, if amount >= SIZE / ALIGN
    unsafe fn move_bits_aligned(&mut self, amount: u16);
    // Safety: May result in undefined behavior, if amount >= SIZE / ALIGN
    unsafe fn move_bits_aligned_with_heads(&mut self, amount: u16) {
        unsafe { self.move_bits_aligned(amount) }
        self.move_heads(amount * const { (Self::SIZE.get() / Self::ALIGN.get() as u32) as u16 })
    }

    // Read / Write
    /// Safety: May result in undefined behavior, if you try to push n > empty_len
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
    /// Safety: May result in undefined behavior, if you try to pull n > len
    #[must_use]
    unsafe fn pull<T>(&mut self, n: BitsU16) -> T;
    #[must_use]
    fn try_pull<T>(&mut self, n: BitsU16) -> Option<T> {
        if self.len() >= n.as_u32() {
            Some(unsafe { self.pull(n) })
        } else {
            None
        }
    }
    /// Safety: May return uninitialized bits, if you try to seek n > len
    unsafe fn seek<T>(&mut self, n: BitsU16) -> T;
    fn try_seek<T>(&mut self, n: BitsU16) -> Option<T> {
        if self.len() >= n.as_u32() {
            Some(unsafe { self.seek(n) })
        } else {
            None
        }
    }
    /// Safety: May return uninitialized bits, if you try to skip n > len
    unsafe fn skip(&mut self, n: BitsU16) {
        let mut n = n;
        while n >= BitsU16::of::<usize>() {
            _ = unsafe { self.pull::<usize>(BitsU16::of::<usize>()) };
            n -= BitsU16::of::<usize>();
        }
        _ = unsafe { self.pull::<usize>(n) };
    }
    fn try_skip(&mut self, n: BitsU16) -> bool {
        if self.len() >= n.as_u32() {
            unsafe { self.skip(n) };
            true
        } else {
            false
        }
    }

    // AES
    fn aes_key_handle(&mut self, key: &u128) -> &Self::AES128Key;
    fn aes_key_handle(&mut self, key: &[u128; 2]) -> &Self::AES256Key;

    const AES_MAX_BLOCKS_LOG2: u8;
    /// Perform an in-place aes-128 encryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn encrypt_aes_128(&mut self, key: u128, blocks: u8);
    /// Perform an in-place aes-256 encryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn encrypt_aes_256(&mut self, key: [u128; 2]);
    /// Perform an in-place aes-128 decryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn decrypt_aes_128(&mut self, key: u128);
    /// Perform an in-place aes-256 decryption, using the given key.
    /// Safety: Pull head must be 128-aligned
    unsafe fn decrypt_aes_256(&mut self, key: [u128; 2]);

    // Cryptography
    // Done: AES
    // Todo: Asymetric encryption
    // Todo: Signing

    // Hashing
    // Todo: Cryptographically secure hash
    // Todo: Checksum
    // Todo: Fast hash

    // Inplace operations
    // Todo: AND
    // Todo: OR
    // Todo: XOR
    // Todo: NOT
    // Todo: Shift
    // Todo: Rotate
    // Todo: Add
    // Todo: Sub
    // Todo: Mul
    // Todo: Div
    // Todo: Mod
    // Todo: Replace
    // Todo: Count Ones

    // Writers
    // Todo: Zeros
    // Todo: Ones
    // Todo: RNG
}
