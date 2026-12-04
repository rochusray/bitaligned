use core::ptr::NonNull;

pub struct BitNonNull<T: Sized> {
    #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
    x86_64: (core::num::NonZeroUsize, core::marker::PhantomData<T>),
    #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
    fallback: (NonNull<T>, u8),
}
impl<T: Sized> Clone for BitNonNull<T> {
    fn clone(&self) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return Self {
            x86_64: self.x86_64,
        };
        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: self.fallback,
        };
    }
    fn clone_from(&mut self, source: &Self) {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64 = source.x86_64;

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback = source.fallback;
    }
}
impl<T: Sized> Copy for BitNonNull<T> {}
impl<T: Sized> PartialEq for BitNonNull<T> {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 == other.x86_64.0;
        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback.0 == other.fallback.0 && self.fallback.1 == other.fallback.1;
    }
    fn ne(&self, other: &Self) -> bool {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 == other.x86_64.0;
        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback.0 != other.fallback.0 || self.fallback.1 != other.fallback.1;
    }
}
impl<T: Sized> Eq for BitNonNull<T> {}
impl<T: Sized> PartialOrd for BitNonNull<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        return Some(self.cmp(other));
    }
}
impl<T: Sized> Ord for BitNonNull<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0.cmp(&other.x86_64.0);
        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self
            .fallback
            .0
            .cmp(&other.fallback.0)
            .then(self.fallback.1.cmp(&other.fallback.1));
    }
}
impl<T: Sized> BitNonNull<T> {
    pub fn new(ptr: NonNull<T>, bit: u8) -> Self {
        assert!(bit < 8);
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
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
        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: (ptr, bit),
        };
    }

    pub fn get(self) -> (NonNull<T>, u8) {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return (self.get_ptr(), self.get_bit());

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback;
    }
    pub fn get_ptr(self) -> NonNull<T> {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return {
            let mut ptr = self.x86_64.0;
            // Safety: The trailing 3 bits store the bit, so they are not part of the non null pointer and can be discarded
            ptr = unsafe { core::num::NonZeroUsize::new_unchecked(ptr.get() >> 3) };
            ptr |= ptr.get() >> (size_of::<usize>() * 8 - 3);
            NonNull::with_exposed_provenance(ptr)
        };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback.0;
    }
    pub fn get_bit(self) -> u8 {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return (self.x86_64.0.get() as u8) & 7;

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return self.fallback.1;
    }

    pub unsafe fn add(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 = unsafe {
            core::num::NonZeroUsize::new_unchecked(
                self.x86_64.0.get() + count * (size_of::<T>() * 8),
            )
        };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: (unsafe { self.fallback.0.add(count) }, self.fallback.1),
        };
    }
    pub unsafe fn byte_add(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() + count * 8) };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: (unsafe { self.fallback.0.byte_add(count) }, self.fallback.1),
        };
    }
    pub unsafe fn bit_add(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() + count) };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return {
            let count = count + self.fallback.1 as usize;
            Self {
                fallback: (
                    unsafe { self.fallback.0.byte_add(count / 8) },
                    count as u8 % 8,
                ),
            }
        };
    }
    pub unsafe fn sub(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return unsafe {
            core::num::NonZeroUsize::new_unchecked(
                self.x86_64.0.get() - count * (size_of::<T>() * 8),
            )
        };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: (unsafe { self.fallback.0.sub(count) }, self.fallback.1),
        };
    }
    pub unsafe fn byte_sub(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() - count * 8) };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return Self {
            fallback: (unsafe { self.fallback.0.byte_sub(count) }, self.fallback.1),
        };
    }
    pub unsafe fn bit_sub(self, count: usize) -> Self {
        #[cfg(all(feature = "platform-conditional-bitptr", target_arch = "x86_64"))]
        return self.x86_64.0 =
            unsafe { core::num::NonZeroUsize::new_unchecked(self.x86_64.0.get() - count) };

        #[cfg(not(all(feature = "platform-conditional-bitptr", target_arch = "x86_64")))]
        return {
            let (bit, overflow) = self.fallback.1.overflowing_sub(count as u8 % 8);
            Self {
                fallback: (
                    unsafe { self.fallback.0.byte_sub(count / 8 + overflow as usize) },
                    bit % 8,
                ),
            }
        };
    }
}
