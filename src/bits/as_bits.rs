use crate::{bits::Bits, sized::BitSized};

pub trait AsBits: Sized {
    fn as_bits<'a>(&'a self) -> Bits<'a, Self>;
}

impl<T: BitSized> AsBits for T {
    #[inline(always)]
    fn as_bits<'a>(&'a self) -> Bits<'a, Self> {
        Bits::new_full(self)
    }
}
