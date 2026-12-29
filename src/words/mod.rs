mod as_words;
pub use as_words::AsWords;

use crate::{
    bits::AsBits,
    ops::{BitIndex, Bitwise, Sequencial},
    sized::BitSized,
};

pub type Word8 = u8;
pub type Word16 = u16;
pub type Word32 = u32;
pub type Word64 = u64;
pub type Word128 = u128;
pub type Word256 = [WordNative; 256 / 8 / size_of::<WordNative>()];
pub type Word512 = [WordNative; 512 / 8 / size_of::<WordNative>()];
pub type Word1024 = [WordNative; 1024 / 8 / size_of::<WordNative>()];

#[cfg(target_pointer_width = "16")]
pub type WordNative = Word16;
#[cfg(target_pointer_width = "32")]
pub type WordNative = Word32;
#[cfg(target_pointer_width = "64")]
pub type WordNative = Word64;

pub type WordSIMD = WordNative;

trait Word: Clone + AsBits + Bitwise + BitIndex + Sequencial + BitSized {}
impl Word for Word8 {}
impl Word for Word16 {}
impl Word for Word32 {}
impl Word for Word64 {}
impl Word for Word128 {}
impl Word for Word256 {}
impl Word for Word512 {}
impl Word for Word1024 {}

#[test]
fn test_word_8() {
    assert_eq!(size_of::<Word8>() * 8, 8);
}
#[test]
fn test_word_16() {
    assert_eq!(size_of::<Word16>() * 8, 16);
}
#[test]
fn test_word_32() {
    assert_eq!(size_of::<Word32>() * 8, 32);
}
#[test]
fn test_word_64() {
    assert_eq!(size_of::<Word64>() * 8, 64);
}
#[test]
fn test_word_128() {
    assert_eq!(size_of::<Word128>() * 8, 128);
}
#[test]
fn test_word_256() {
    assert_eq!(size_of::<Word256>() * 8, 256);
}
#[test]
fn test_word_512() {
    assert_eq!(size_of::<Word512>() * 8, 512);
}
#[test]
fn test_word_1024() {
    assert_eq!(size_of::<Word1024>() * 8, 1024);
}
