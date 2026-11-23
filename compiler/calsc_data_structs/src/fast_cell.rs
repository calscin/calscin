/// A version of [`RefCell`](std::cell::RefCell) and [`Cell`](std::cell::Cell) without runtime checks whilst still being safe.
///
/// This guarantees runtime safety by forcing any obtaining of the value to be within a *guard*. A guard is a function or closure that is provided
/// when interacting with the value within a [`FastCell`]. These guarantee that any work or *copying* happens within guards, preventing the presence of
/// memory bugs or borrow checker violations.
///
#[repr(transparent)]
pub struct FastCell<T> {
    inner: T,
}

impl<T> FastCell<T> {
    pub const fn new(inner: T) -> Self {
        Self { inner }
    }

    #[inline]
    pub fn immutable_guard<'a, F, R>(&'a self, f: F) -> R
    where
        F: FnOnce(&'a T) -> R,
    {
        f(&self.inner)
    }

    #[inline]
    pub fn mutable_guard<'a, F, R>(&'a self, f: F) -> R
    where
        F: FnOnce(&'a mut T) -> R,
    {
        let ptr = self as *const FastCell<T> as *const T as *mut T;
        let mut_ref = unsafe { ptr.as_mut_unchecked() };

        f(mut_ref)
    }
}
