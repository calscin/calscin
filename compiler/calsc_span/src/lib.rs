use std::ops::{Add, Deref, Sub};

pub mod span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BytePos(pub(crate) u32);

impl Add for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: Self) -> BytePos {
        Self(self.0 + rhs.0)
    }
}

impl Add<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: u32) -> BytePos {
        Self(self.0 + rhs)
    }
}

impl Sub for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl Sub<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: u32) -> Self::Output {
        Self(self.0 - rhs)
    }
}

impl Deref for BytePos {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<u32> for BytePos {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
