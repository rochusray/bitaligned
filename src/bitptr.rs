use core::{marker::PhantomData, ptr::NonNull};

pub struct BitNonNull<T: Sized> {
    #[cfg(target_arch = "x86_64")]
    x86_64: (core::num::NonZeroUsize, PhantomData<T>),
    #[cfg(not(target_arch = "x86_64"))]
    fallback: (NonNull<T>, u8),
}
impl<T: Sized> Clone for BitNonNull<T> {
    fn clone(&self) -> Self {
        #[cfg(target_arch = "x86_64")]
        return Self {
            x86_64: self.x86_64,
        };
        #[cfg(not(target_arch = "x86_64"))]
        return Self {
            fallback: self.fallback,
        };
    }
    fn clone_from(&mut self, source: &Self) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64 = source.x86_64;

        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback = source.fallback;
    }
}
impl<T: Sized> Copy for BitNonNull<T> {}
impl<T: Sized> PartialEq for BitNonNull<T> {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 == other.x86_64.0;
        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback.0 == other.fallback.0 && self.fallback.1 == other.fallback.1;
    }
    fn ne(&self, other: &Self) -> bool {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 == other.x86_64.0;
        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback.0 != other.fallback.0 || self.fallback.1 != other.fallback.1;
    }
}
impl<T: Sized> Eq for BitNonNull<T> {}
impl<T: Sized> PartialOrd for BitNonNull<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0.partial_cmp(&other.x86_64.0);
        #[cfg(not(target_arch = "x86_64"))]
        return self
            .fallback
            .0
            .partial_cmp(other.fallback.0)
            .and_then(|ord| ord.then(self.fallback.1.partial_cmp(other.fallback.1)));
    }
    fn ge(&self, other: &Self) -> bool {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 <= other.x86_64.0;
        #[cfg(not(target_arch = "x86_64"))]
        return;
    }
}
impl<T: Sized> BitNonNull<T> {
    pub fn new(ptr: NonNull<T>, bit: u8) -> Self {
        assert!(bit < 8);
        #[cfg(target_arch = "x86_64")]
        return Self {
            x86_64: (
                {
                    let mut ptr = ptr.expose_provenance();
                    // Safety: The address of the pointer is not contained in the last 3 bits,
                    // so assuming that the address isn't 0, discarding the last 3 bits will not result in 0.
                    ptr = unsafe { core::num::NonZeroUsize::new_unchecked(ptr.get() << 3) };
                    ptr |= bit as usize;
                    ptr
                },
                PhantomData::default(),
            ),
        };
        #[cfg(not(target_arch = "x86_64"))]
        return Self {
            fallback: (ptr, bit),
        };
    }

    pub fn get(self) -> (NonNull<T>, u8) {
        #[cfg(target_arch = "x86_64")]
        return (self.get_ptr(), self.get_bit());

        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback;
    }
    pub fn get_ptr(self) -> NonNull<T> {
        #[cfg(target_arch = "x86_64")]
        return {
            let mut ptr = self.x86_64.0;
            // Safety: The trailing 3 bits store the bit, so they are not part of the non null pointer and can be discarded
            ptr = unsafe { core::num::NonZeroUsize::new_unchecked(ptr.get() >> 3) };
            ptr |= ptr.get() >> (size_of::<usize>() * 8 - 3);
            NonNull::with_exposed_provenance(ptr)
        };

        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback.0;
    }
    pub fn get_bit(self) -> u8 {
        #[cfg(target_arch = "x86_64")]
        return (self.x86_64.0.get() as u8) & 7;

        #[cfg(not(target_arch = "x86_64"))]
        return self.fallback.1;
    }

    pub unsafe fn add(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 = unsafe {
            core::num::NonZeroUsize::new_unchecked(
                self.x86_64.0.get() + count * (size_of::<T>() * 8),
            )
        };

        #[cfg(not(target_arch = "x86_64"))]
        return unsafe { self.fallback.0.add(count) };
    }
    pub unsafe fn byte_add(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() + count * 8) };

        #[cfg(not(target_arch = "x86_64"))]
        return unsafe { self.fallback.0.byte_add(count) };
    }
    pub unsafe fn bit_add(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() + count) };

        #[cfg(not(target_arch = "x86_64"))]
        return {
            let count = count + self.fallback.1 as usize;
            self.fallback.1 = count as u8 % 8;
            unsafe { self.fallback.0.byte_add(count / 8) };
        };
    }
    pub unsafe fn sub(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 = unsafe {
            core::num::NonZeroUsize::new_unchecked(
                self.x86_64.0.get() - count * (size_of::<T>() * 8),
            )
        };

        #[cfg(not(target_arch = "x86_64"))]
        return unsafe { self.fallback.0.sub(count) };
    }
    pub unsafe fn byte_sub(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() - count * 8) };

        #[cfg(not(target_arch = "x86_64"))]
        return unsafe { self.fallback.0.byte_sub(count) };
    }
    pub unsafe fn bit_sub(&mut self, count: usize) {
        #[cfg(target_arch = "x86_64")]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() - count) };

        #[cfg(not(target_arch = "x86_64"))]
        return {
            let (bit, overflow) = self.fallback.1.overflowing_sub(count as u8 % 8);
            self.fallback.1 = bit % 8;
            let mut count = count / 8;
            count += overflow as usize;
            self.fallback.0 = unsafe { self.fallback.0.byte_sub(count) };
        };
    }
}
