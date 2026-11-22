use std::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, Mul, Not,
    Sub,
};

pub trait BitInt:
    Add
    + Sub
    + Mul
    + Div
    + AddAssign
    + BitAnd
    + Sized
    + BitAndAssign
    + BitOr
    + BitOrAssign
    + BitXor
    + BitXorAssign
    + Clone
    + Copy
    + PartialEq
    + Eq
    + Ord
    + PartialOrd
    + Not
{
    const BITS: usize;
}

macro_rules! int_trait_impl {
    (
        $($ty:ty),*
    ) => {
        $(
            impl BitInt for $ty {
                const BITS: usize = (<$ty>::BITS) as usize;
            }
        )+
    };
}

int_trait_impl!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);
