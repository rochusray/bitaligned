use crate::Bit;

pub trait BitSized: Sized {
    const BITS: u32;
}

impl BitSized for bool {
    const BITS: u32 = 1;
}
impl BitSized for Bit {
    const BITS: u32 = 1;
}
impl BitSized for i8 {
    const BITS: u32 = 8;
}
impl BitSized for u8 {
    const BITS: u32 = 8;
}
impl BitSized for i16 {
    const BITS: u32 = 16;
}
impl BitSized for u16 {
    const BITS: u32 = 16;
}
impl BitSized for i32 {
    const BITS: u32 = 32;
}
impl BitSized for u32 {
    const BITS: u32 = 32;
}
impl BitSized for i64 {
    const BITS: u32 = 64;
}
impl BitSized for u64 {
    const BITS: u32 = 64;
}
impl BitSized for i128 {
    const BITS: u32 = 128;
}
impl BitSized for u128 {
    const BITS: u32 = 128;
}
impl BitSized for isize {
    const BITS: u32 = size_of::<isize>() as u32 * 8;
}
impl BitSized for usize {
    const BITS: u32 = size_of::<usize>() as u32 * 8;
}

impl<T: BitSized, const N: usize> BitSized for [T; N] {
    const BITS: u32 = {
        let bits = N.strict_mul(T::BITS as usize);
        assert!(bits.bit_width() <= 32);
        bits as u32
    };
}
