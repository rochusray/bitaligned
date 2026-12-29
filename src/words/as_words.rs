use core::mem::transmute;

use crate::words::{Word, Word8, Word16, Word32, Word64, Word128, Word256, Word512};

#[doc(hidden)]
pub trait AsWords {
    #[allow(private_bounds)]
    type Iter: IntoIterator<Item: Word, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter8: IntoIterator<Item = Word8, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter16: IntoIterator<Item = Word16, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter32: IntoIterator<Item = Word32, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter64: IntoIterator<Item = Word64, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter128: IntoIterator<Item = Word128, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter256: IntoIterator<Item = Word256, IntoIter: DoubleEndedIterator + ExactSizeIterator>;
    type Iter512: IntoIterator<Item = Word512, IntoIter: DoubleEndedIterator + ExactSizeIterator>;

    #[must_use]
    #[doc(hidden)]
    fn from_words(words: Self::Iter) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_8(words: Self::Iter8) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_16(words: Self::Iter16) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_32(words: Self::Iter32) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_64(words: Self::Iter64) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_128(words: Self::Iter128) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_256(words: Self::Iter256) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_512(words: Self::Iter512) -> Self;

    #[must_use]
    #[doc(hidden)]
    fn into_words(self) -> Self::Iter;
    #[must_use]
    #[doc(hidden)]
    fn into_words_8(self) -> Self::Iter8;
    #[must_use]
    #[doc(hidden)]
    fn into_words_16(self) -> Self::Iter16;
    #[must_use]
    #[doc(hidden)]
    fn into_words_32(self) -> Self::Iter32;
    #[must_use]
    #[doc(hidden)]
    fn into_words_64(self) -> Self::Iter64;
    #[must_use]
    #[doc(hidden)]
    fn into_words_128(self) -> Self::Iter128;
    #[must_use]
    #[doc(hidden)]
    fn into_words_256(self) -> Self::Iter256;
    #[must_use]
    #[doc(hidden)]
    fn into_words_512(self) -> Self::Iter512;
}

impl AsWords for Word8 {
    type Iter = [Word8; 1];
    type Iter8 = [Word8; 1];
    type Iter16 = [Word16; 1];
    type Iter32 = [Word32; 1];
    type Iter64 = [Word64; 1];
    type Iter128 = [Word128; 1];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        words[0].into_words_8()[0]
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        words[0].into_words_8()[0]
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        words[0].into_words_8()[0]
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        words[0].into_words_8()[0]
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0].into_words_8()[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_8()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        [self]
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        [self as u16]
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        [self as u32]
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        [self as u64]
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        [self as u128]
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [Word256::from_words_128([self.into_words_128()[0], 0])]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self.into_words_128()[0], 0, 0, 0])]
    }
}
impl AsWords for Word16 {
    type Iter = [Word16; 1];
    type Iter8 = [Word8; 2];
    type Iter16 = [Word16; 1];
    type Iter32 = [Word32; 1];
    type Iter64 = [Word64; 1];
    type Iter128 = [Word128; 1];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        Self::from_ne_bytes(words)
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        words[0].into_words_16()[0]
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        words[0].into_words_16()[0]
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        words[0].into_words_16()[0]
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0].into_words_16()[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_16()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        self.to_ne_bytes()
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        [self]
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        [self as u32]
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        [self as u64]
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        [self as u128]
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [Word256::from_words_128([self.into_words_128()[0], 0])]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self.into_words_128()[0], 0, 0, 0])]
    }
}
impl AsWords for Word32 {
    type Iter = [Word32; 1];
    type Iter8 = [Word8; 4];
    type Iter16 = [Word16; 2];
    type Iter32 = [Word32; 1];
    type Iter64 = [Word64; 1];
    type Iter128 = [Word128; 1];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        Self::from_ne_bytes(words)
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        words[0].into_words_32()[0]
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        words[0].into_words_32()[0]
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0].into_words_32()[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_32()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        self.to_ne_bytes()
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        [self]
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        [self as u64]
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        [self as u128]
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [Word256::from_words_128([self.into_words_128()[0], 0])]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self.into_words_128()[0], 0, 0, 0])]
    }
}
impl AsWords for Word64 {
    type Iter = [Word64; 1];
    type Iter8 = [Word8; 8];
    type Iter16 = [Word16; 4];
    type Iter32 = [Word32; 2];
    type Iter64 = [Word64; 1];
    type Iter128 = [Word128; 1];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        Self::from_ne_bytes(words)
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        words[0].into_words_64()[0]
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0].into_words_64()[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_64()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        self.to_ne_bytes()
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        [self]
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        [self as u128]
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [Word256::from_words_128([self.into_words_128()[0], 0])]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self.into_words_128()[0], 0, 0, 0])]
    }
}
impl AsWords for Word128 {
    type Iter = [Word128; 1];
    type Iter8 = [Word8; 16];
    type Iter16 = [Word16; 8];
    type Iter32 = [Word32; 4];
    type Iter64 = [Word64; 2];
    type Iter128 = [Word128; 1];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        Self::from_ne_bytes(words)
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0].into_words_128()[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_128()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        self.to_ne_bytes()
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        [self]
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [Word256::from_words_128([self, 0])]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self, 0, 0, 0])]
    }
}
impl AsWords for Word256 {
    type Iter = [Word256; 1];
    type Iter8 = [Word8; 32];
    type Iter16 = [Word16; 16];
    type Iter32 = [Word32; 8];
    type Iter64 = [Word64; 4];
    type Iter128 = [Word128; 2];
    type Iter256 = [Word256; 1];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0].into_words_256()[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        [self]
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [Word512::from_words_128([self.into_words_128()[0], 0, 0, 0])]
    }
}
impl AsWords for Word512 {
    type Iter = [Word512; 1];
    type Iter8 = [Word8; 64];
    type Iter16 = [Word16; 32];
    type Iter32 = [Word32; 16];
    type Iter64 = [Word64; 8];
    type Iter128 = [Word128; 4];
    type Iter256 = [Word256; 2];
    type Iter512 = [Word512; 1];

    #[inline(always)]
    fn from_words(words: Self::Iter) -> Self {
        words[0]
    }
    #[inline(always)]
    fn from_words_8(words: Self::Iter8) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_16(words: Self::Iter16) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_32(words: Self::Iter32) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_64(words: Self::Iter64) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_128(words: Self::Iter128) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_256(words: Self::Iter256) -> Self {
        unsafe { transmute(words) }
    }
    #[inline(always)]
    fn from_words_512(words: Self::Iter512) -> Self {
        words[0]
    }

    #[inline(always)]
    fn into_words(self) -> Self::Iter {
        [self]
    }
    #[inline(always)]
    fn into_words_8(self) -> Self::Iter8 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_16(self) -> Self::Iter16 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_32(self) -> Self::Iter32 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_64(self) -> Self::Iter64 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_128(self) -> Self::Iter128 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_256(self) -> Self::Iter256 {
        unsafe { transmute(self) }
    }
    #[inline(always)]
    fn into_words_512(self) -> Self::Iter512 {
        [self]
    }
}
