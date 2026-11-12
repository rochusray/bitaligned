pub trait BitRingBuffer {
    const CAPACITY: u16;
    type Buffer;
    type ReadError;
    type WriteError;

    #[must_use]
    fn read_head(&self) -> u16;
    #[must_use]
    fn write_head(&self) -> u16;
    #[must_use]
    fn read_len(&self) -> u16;
    #[must_use]
    fn write_len(&self) -> u16;

    #[must_use]
    fn new() -> Self;
    #[must_use]
    fn from_buffer(buffer: Self::Buffer, offset: u16) -> Self;

    #[must_use]
    fn write<I>(&mut self, item: I, offset: u16, n: u16) -> Result<(), Self::WriteError>;

    #[must_use]
    fn read<O>(&mut self, offset: u16, n: u16) -> Result<O, Self::ReadError>;
    #[must_use]
    fn peek<O>(&mut self, offset: u16, n: u16) -> Result<O, Self::ReadError>;

    fn step<O>(&mut self, n: u16);
    fn clear(&mut self);
}
