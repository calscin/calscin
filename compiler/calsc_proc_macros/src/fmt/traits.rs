use std::fmt::Debug;

pub trait Presence {
    type Inner;

    fn is_present(&self) -> bool;
    fn unwrap_ref(&self) -> &Self::Inner;
}

impl<T, E: Debug> Presence for Result<T, E> {
    type Inner = T;

    #[inline(always)]
    fn is_present(&self) -> bool {
        self.is_ok()
    }

    #[inline(always)]
    fn unwrap_ref(&self) -> &T {
        self.as_ref().unwrap()
    }
}

impl<T> Presence for Option<T> {
    type Inner = T;

    #[inline(always)]
    fn is_present(&self) -> bool {
        self.is_some()
    }

    fn unwrap_ref(&self) -> &T {
        self.as_ref().unwrap()
    }
}
