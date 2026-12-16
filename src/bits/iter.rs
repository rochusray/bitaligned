use crate::{Bit, bits::Bits};

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct BitIterator<'a, T: Sized, const REV: bool> {
    pub(in crate::bits) bits: Bits<'a, T, REV>,
}
impl<'a, T: Sized, const REV: bool> Iterator for BitIterator<'a, T, REV> {
    type Item = Bit;
    fn next(&mut self) -> Option<Bit> {
        todo!()
    }
}
