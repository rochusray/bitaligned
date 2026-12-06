use core::{
    cmp::Ordering,
    mem::transmute,
    ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Mul, MulAssign, Not},
};

#[repr(transparent)]
pub struct Bit {
    bit: bool,
}
impl Bit {
    pub const ZERO: Bit = Bit { bit: false };
    pub const ONE: Bit = Bit { bit: true };

    #[inline(always)]
    pub const fn new(bit: bool) -> Bit {
        Bit { bit }
    }

    #[inline(always)]
    pub const fn is_1(self) -> bool {
        self.bit
    }
    #[inline(always)]
    pub const fn is_0(self) -> bool {
        !self.bit
    }

    pub fn splat<T>(self) -> T
    where
        T: Not<Output = T>,
    {
        if self.is_1() {
            !unsafe { core::mem::zeroed() }
        } else {
            unsafe { core::mem::zeroed() }
        }
    }

    #[inline]
    pub fn then_some<T>(self, t: T) -> Option<T> {
        if self.is_1() { Some(t) } else { None }
    }
    #[inline]
    pub fn then<T, F: FnOnce() -> T>(self, f: F) -> Option<T> {
        if self.is_1() { Some(f()) } else { None }
    }
    #[inline]
    pub fn ok_or<E>(self, err: E) -> Result<(), E> {
        if self.is_1() { Ok(()) } else { Err(err) }
    }
    #[inline]
    pub fn ok_or_else<E, F: FnOnce() -> E>(self, f: F) -> Result<(), E> {
        if self.is_1() { Ok(()) } else { Err(f()) }
    }

    #[inline]
    pub fn select<T>(self, zero: T, one: T) -> T {
        if self.is_1() { one } else { zero }
    }

    #[inline(always)]
    pub const fn toggle(&mut self) {
        self.bit = !self.bit;
    }
}
impl Default for Bit {
    #[inline(always)]
    fn default() -> Self {
        Self::ZERO
    }
}
impl Clone for Bit {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self { bit: self.bit }
    }
    #[inline(always)]
    fn clone_from(&mut self, source: &Self) {
        self.bit = source.bit;
    }
}
impl Copy for Bit {}

impl PartialEq for Bit {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        (*self ^ !*other).bit
    }
    #[inline(always)]
    fn ne(&self, other: &Self) -> bool {
        (*self ^ *other).bit
    }
}
impl Eq for Bit {}
impl PartialOrd for Bit {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
    #[inline(always)]
    fn ge(&self, other: &Self) -> bool {
        (*self | !*other).bit
    }
    #[inline(always)]
    fn gt(&self, other: &Self) -> bool {
        (*self & !*other).bit
    }
    #[inline(always)]
    fn le(&self, other: &Self) -> bool {
        (*other | !*self).bit
    }
    #[inline(always)]
    fn lt(&self, other: &Self) -> bool {
        (*other & !*self).bit
    }
}
impl Ord for Bit {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        assert_eq!(Ordering::Less as i8, -1);
        assert_eq!(Ordering::Equal as i8, 0);
        assert_eq!(Ordering::Greater as i8, 1);

        unsafe { transmute((self.bit as i8) - (other.bit as i8)) }
    }
    #[inline]
    fn clamp(self, min: Self, max: Self) -> Self {
        assert!(min <= max);
        self.max(min).min(max)
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self | other
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self & other
    }
}

impl BitAnd for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self::Output {
        (self.bit & rhs.bit).into()
    }
}
impl BitAnd<&Bit> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: &Self) -> Self::Output {
        (self.bit & rhs.bit).into()
    }
}
impl BitAndAssign for Bit {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.bit &= rhs.bit;
    }
}
impl BitOr for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self::Output {
        (self.bit | rhs.bit).into()
    }
}
impl BitOr<&Bit> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: &Self) -> Self::Output {
        (self.bit | rhs.bit).into()
    }
}
impl BitOrAssign for Bit {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.bit |= rhs.bit;
    }
}
impl BitXor for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self::Output {
        (self.bit ^ rhs.bit).into()
    }
}
impl BitXor<&Bit> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: &Self) -> Self::Output {
        (self.bit ^ rhs.bit).into()
    }
}
impl BitXorAssign for Bit {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) {
        self.bit ^= rhs.bit;
    }
}
impl Not for Bit {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self::Output {
        (!self.bit).into()
    }
}

// Bool compat
impl From<bool> for Bit {
    #[inline(always)]
    fn from(value: bool) -> Self {
        Self { bit: value }
    }
}
impl Into<bool> for Bit {
    #[inline(always)]
    fn into(self) -> bool {
        self.bit
    }
}
impl PartialEq<bool> for Bit {
    #[inline(always)]
    fn eq(&self, other: &bool) -> bool {
        self.bit == *other
    }
    #[inline(always)]
    fn ne(&self, other: &bool) -> bool {
        self.bit != *other
    }
}
impl BitAnd<bool> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: bool) -> Self::Output {
        (self.bit & rhs).into()
    }
}
impl BitAndAssign<bool> for Bit {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: bool) {
        self.bit &= rhs;
    }
}
impl BitOr<bool> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: bool) -> Self::Output {
        (self.bit | rhs).into()
    }
}
impl BitOrAssign<bool> for Bit {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: bool) {
        self.bit |= rhs;
    }
}
impl BitXor<bool> for Bit {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: bool) -> Self::Output {
        (self.bit ^ rhs).into()
    }
}
impl BitXorAssign<bool> for Bit {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: bool) {
        self.bit ^= rhs;
    }
}

// Integer compat
macro_rules! bit_integer_compat {
    ($ty:ty $(as $as_ty:ty)?) => {
        impl TryFrom<$ty> for Bit {
            type Error = core::num::TryFromIntError;
            #[inline(always)]
            fn try_from(value: $ty) -> Result<Self, Self::Error> {
                bool::try_from(value $(as $as_ty)?).map(|bit| Bit::from(bit))
            }
        }
        impl Into<$ty> for Bit {
            #[inline(always)]
            fn into(self) -> $ty {
                self.is_1() as $ty
            }
        }
        impl PartialEq<$ty> for Bit {
            #[inline(always)]
            fn eq(&self, other: &$ty) -> bool {
                self.is_1() as $ty == *other
            }
            #[inline(always)]
            fn ne(&self, other: &$ty) -> bool {
                self.is_1() as $ty != *other
            }
        }
        impl Mul<$ty> for Bit {
            type Output = $ty;
            #[inline]
            fn mul(self, rhs: $ty) -> Self::Output {
                self.splat::<$ty>() & rhs
            }
        }
        impl MulAssign<Bit> for $ty {
            fn mul_assign(&mut self, rhs: Bit) {
                self.bitand_assign(rhs.splat::<$ty>());
            }
        }
    };
}
bit_integer_compat!(i8);
bit_integer_compat!(u8);
bit_integer_compat!(i16);
bit_integer_compat!(u16);
bit_integer_compat!(i32);
bit_integer_compat!(u32);
bit_integer_compat!(i64);
bit_integer_compat!(u64);
bit_integer_compat!(i128);
bit_integer_compat!(u128);
#[cfg(target_pointer_width = "16")]
bit_integer_compat!(isize as i16);
#[cfg(target_pointer_width = "32")]
bit_integer_compat!(isize as i32);
#[cfg(target_pointer_width = "64")]
bit_integer_compat!(isize as i64);
#[cfg(target_pointer_width = "16")]
bit_integer_compat!(usize as u16);
#[cfg(target_pointer_width = "32")]
bit_integer_compat!(usize as u32);
#[cfg(target_pointer_width = "64")]
bit_integer_compat!(usize as u64);
