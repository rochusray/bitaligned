use crate::{Bit, bits::Bits};

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct BitIterator<'a, T: Sized> {
    pub(in crate::bits) bits: Bits<'a, T>,
}
impl<'a, T: Sized> Iterator for BitIterator<'a, T> {
    type Item = Bit;
    fn next(&mut self) -> Option<Bit> {
        todo!()
    }
}
