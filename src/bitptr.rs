use anysize::{BitsUSize, BytesUSize};
use bounded_integer::BoundedU8;

pub type BitOffset = BoundedU8<0, 7>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct BitPtr<T> {
    inner: *mut T,
}
impl<T> BitPtr<T> {
    const BIT_MASK_BITS: u8 = 3;
    const BIT_MASK_SHIFT: u32 = usize::BITS - Self::BIT_MASK_BITS as u32;
    const BIT_MASK: usize = ((1 << Self::BIT_MASK_BITS) - 1) << Self::BIT_MASK_SHIFT;
    const BYTE_MASK_BITS: u8 = align_of::<T>().ilog2() as u8;
    const BYTE_MASK: usize = (1 << Self::BYTE_MASK_BITS) - 1;
    pub const BYTE_OFFSET_WIDTH: u8 = Self::BYTE_MASK_BITS;
    pub const BIT_OFFSET_WIDTH: u8 = Self::BIT_MASK_BITS;
    pub const SUB_ALIGN_OFFSET_WIDTH: u8 = Self::BYTE_OFFSET_WIDTH + Self::BIT_OFFSET_WIDTH;

    pub fn new(byte_aligned: *mut T, bit_offset: BitOffset) -> Self {
        assert_eq!(byte_aligned.addr() & Self::BIT_MASK, 0);

        Self {
            inner: byte_aligned
                .map_addr(|addr| addr | ((bit_offset.get() as usize) << Self::BIT_MASK_SHIFT)),
        }
    }

    pub fn from_bit_aligned(ptr: *mut T) -> Self {
        Self {
            inner: (ptr as usize).rotate_right(Self::BIT_MASK_BITS as u32) as *mut T,
        }
    }
    pub fn from_byte_aligned(ptr: *mut T) -> Self {
        assert_eq!(ptr.addr() & Self::BIT_MASK, 0);

        Self { inner: ptr }
    }
    pub fn from_aligned(ptr: *mut T) -> Self {
        assert_eq!(ptr.addr() & Self::BIT_MASK, 0);
        assert_eq!(ptr.addr() & Self::BYTE_MASK, 0);

        Self { inner: ptr }
    }

    pub fn as_bit_aligned(self) -> *mut T {
        (self.inner as usize).rotate_left(Self::BIT_MASK_BITS as u32) as *mut T
    }
    pub fn as_byte_aligned(self) -> *mut T {
        self.inner.map_addr(|addr| addr & !Self::BIT_MASK)
    }
    pub fn as_aligned(self) -> *mut T {
        self.inner
            .map_addr(|addr| addr & !(Self::BIT_MASK | Self::BYTE_MASK))
    }

    fn bit_offset_usize(ptr: *mut T) -> BitsUSize {
        (ptr.map_addr(|addr| addr & Self::BIT_MASK).addr() >> Self::BIT_MASK_SHIFT).into()
    }
    pub fn bit_offset(self) -> BitOffset {
        let offset = Self::bit_offset_usize(self.inner).as_u8().get();
        unsafe { BitOffset::new_unchecked(offset) }
    }
    pub fn byte_offset(self) -> BytesUSize {
        if Self::BYTE_OFFSET_WIDTH == 0 {
            return 0.into();
        }

        self.inner
            .map_addr(|addr| addr & Self::BYTE_MASK)
            .addr()
            .into()
    }
    pub fn sub_align_offset(self) -> BitsUSize {
        if Self::BYTE_OFFSET_WIDTH == 0 {
            return Self::bit_offset_usize(self.inner);
        }

        self.inner
            .map_addr(|addr| addr & (Self::BYTE_MASK | Self::BIT_MASK))
            .addr()
            .rotate_left(Self::BIT_MASK_BITS as u32)
            .into()
    }

    pub fn set_bit_offset(&mut self, offset: BitOffset) {
        self.inner = self.inner.map_addr(|addr| {
            (addr & !Self::BIT_MASK) | ((offset.get() as usize) << Self::BIT_MASK_SHIFT)
        });
    }
    pub fn set_byte_offset(&mut self, offset: BytesUSize) {
        assert!(offset.get() <= Self::BYTE_MASK);

        if Self::BYTE_OFFSET_WIDTH == 0 {
            return;
        }

        self.inner = self
            .inner
            .map_addr(|addr| (addr & !Self::BYTE_MASK) | offset.get());
    }
    pub fn set_sub_align_offset(&mut self, offset: BitsUSize) {
        assert!(offset.get() <= (1 << (Self::SUB_ALIGN_OFFSET_WIDTH as usize)) - 1);

        if Self::BYTE_OFFSET_WIDTH == 0 {
            return self.set_bit_offset(unsafe { BitOffset::new_unchecked(offset.as_u8().get()) });
        }

        self.inner = self.inner.map_addr(|addr| {
            (addr & !(Self::BIT_MASK | Self::BYTE_MASK))
                | offset.get().rotate_right(Self::BIT_MASK_SHIFT)
        });
    }

    fn add_raw(self, offset: usize) -> Self {
        Self {
            inner: self.inner.map_addr(|addr| addr.wrapping_add(offset)),
        }
    }
    pub fn add_bits(self, offset: BitsUSize) -> Self {
        self.add_raw(offset.get().rotate_right(Self::BIT_MASK_BITS as u32))
    }
    pub fn add_bytes(self, offset: BytesUSize) -> Self {
        self.add_raw(offset.get())
    }
    pub fn add_aligned(self, offset: usize) -> Self {
        self.add_raw(offset * align_of::<T>())
    }

    fn sub_raw(self, offset: usize) -> Self {
        Self {
            inner: self.inner.map_addr(|addr| addr.wrapping_sub(offset)),
        }
    }
    pub fn sub_bits(self, offset: BitsUSize) -> Self {
        self.sub_raw(offset.get().rotate_right(Self::BIT_MASK_BITS as u32))
    }
    pub fn sub_bytes(self, offset: BytesUSize) -> Self {
        self.sub_raw(offset.get())
    }
    pub fn sub_aligned(self, offset: usize) -> Self {
        self.sub_raw(offset * align_of::<T>())
    }
}

impl<T> From<*mut T> for BitPtr<T> {
    fn from(value: *mut T) -> Self {
        Self::from_byte_aligned(value)
    }
}

#[test]
fn bitptr_new() {
    let mut a: u32 = 0x01234567;
    let ptr = core::ptr::from_mut(&mut a);
    let bit_ptr: BitPtr<_> = ptr.into();
    let bit_ptr = BitPtr::new(bit_ptr.as_byte_aligned(), BitOffset::const_new::<0>());
    assert_eq!(bit_ptr.as_aligned(), ptr);
}

#[test]
fn bitptr_add_sub_bytes() {
    let mut a: u32 = 0x01234567;
    let ptr = BitPtr::from_byte_aligned(&mut a);
    let byte_ptr = ptr.add_bytes(BytesUSize::new(2));
    assert_eq!(unsafe { *(byte_ptr.as_byte_aligned() as *mut u8) }, 0x23);
    assert_eq!(byte_ptr.as_aligned(), ptr.as_byte_aligned());

    let byte_ptr = byte_ptr.sub_bytes(BytesUSize::new(2));
    assert_eq!(byte_ptr.as_byte_aligned(), ptr.as_byte_aligned())
}

#[test]
fn bitptr_add_sub_bits() {
    let mut a: u32 = 0x12344321;
    let ptr = BitPtr::from_byte_aligned(&mut a);
    let bit_ptr = ptr.add_bits(BitsUSize::new(13));
    assert_eq!(bit_ptr.bit_offset(), BitOffset::const_new::<5>());
    assert_eq!(bit_ptr.byte_offset(), BytesUSize::new(1));
    assert_eq!(unsafe { *(bit_ptr.as_byte_aligned() as *mut u8) }, 0x43);

    let bit_ptr = bit_ptr.sub_bits(BitsUSize::new(10));
    assert_eq!(bit_ptr.bit_offset(), BitOffset::const_new::<3>());
    assert_eq!(bit_ptr.byte_offset(), BytesUSize::new(0));
    assert_eq!(unsafe { *(bit_ptr.as_byte_aligned() as *mut u8) }, 0x21);
}

#[test]
fn bitptr_add_sub_aligned() {
    let mut a: u32 = 0x12344321;
    let ptr = BitPtr::from_aligned(&mut a);
    let ptr_aligned = ptr.add_aligned(2);
    let ptr_byte_aligned = ptr.add_bytes(BytesUSize::new(8));
    assert_eq!(ptr_aligned, ptr_byte_aligned);

    let ptr_aligned = ptr.sub_aligned(5);
    let ptr_byte_aligned = ptr.sub_bytes(BytesUSize::new(20));
    assert_eq!(ptr_aligned, ptr_byte_aligned);
}
