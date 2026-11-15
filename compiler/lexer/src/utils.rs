use std::str::Chars;

/// Allows [`Chars`] to be peekable by cloning cheap copies of the char iterator.
#[derive(Clone)]
#[repr(transparent)]
pub struct PeekableChars<'a> {
    pub inner: Chars<'a>,
}

impl<'a> PeekableChars<'a> {
    pub fn peek(&self) -> Option<char> {
        let mut copy = self.inner.clone();
        copy.next()
    }

    pub fn peek_n<const N: usize>(&self) -> Option<char> {
        let mut copy = self.inner.clone();

        for _ in 0..N {
            if copy.next().is_none() {
                return None;
            }
        }

        copy.next()
    }
}

impl<'a> From<Chars<'a>> for PeekableChars<'a> {
    fn from(value: Chars<'a>) -> Self {
        Self { inner: value }
    }
}
