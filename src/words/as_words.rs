use crate::words::{Word, Word8, Word16, Word32, Word64, Word128, Word256, Word512};

#[doc(hidden)]
pub trait AsWords {
    #[allow(private_bounds)]
    type Iter: IntoIterator<Item: Word>;
    type Iter8: IntoIterator<Item = Word8>;
    type Iter16: IntoIterator<Item = Word16>;
    type Iter32: IntoIterator<Item = Word32>;
    type Iter64: IntoIterator<Item = Word64>;
    type Iter128: IntoIterator<Item = Word128>;
    type Iter256: IntoIterator<Item = Word256>;
    type Iter512: IntoIterator<Item = Word512>;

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

    #[must_use]
    #[doc(hidden)]
    fn from_words(primitive: Self::Iter) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_8(primitive: Self::Iter8) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_16(primitive: Self::Iter16) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_32(primitive: Self::Iter32) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_64(primitive: Self::Iter64) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_128(primitive: Self::Iter128) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_256(primitive: Self::Iter256) -> Self;
    #[must_use]
    #[doc(hidden)]
    fn from_words_512(primitive: Self::Iter512) -> Self;
}
