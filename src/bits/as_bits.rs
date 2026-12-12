use crate::{
    bits::{Bits, MutBits},
    sized::BitSized,
};

pub trait AsBits: Sized {
    fn as_bits<'a>(&'a self) -> Bits<'a, Self>;
}
pub trait AsMutBits: Sized {
    fn as_mut_bits<'a>(&'a mut self) -> MutBits<'a, Self>;
}

impl<T: BitSized> AsBits for T {
    #[inline(always)]
    fn as_bits<'a>(&'a self) -> Bits<'a, Self> {
        Bits::new_full(self)
    }
}
impl<T: BitSized> AsMutBits for T {
    #[inline(always)]
    fn as_mut_bits<'a>(&'a mut self) -> MutBits<'a, Self> {
        MutBits::new_full(self)
    }
}
