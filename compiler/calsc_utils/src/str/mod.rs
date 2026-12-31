//! # String Utilities
//! Utilities related to strings and text.

use std::{
    fmt::{Debug, Display},
    str::CharIndices,
};

use crate::common_fmt;

/// Allows [`CharIndices`] to be peekable by cloning cheap copies of the char iterator.
#[derive(Clone)]
#[must_use = "iterators must be used"]
#[repr(transparent)]
pub struct PeekableChars<'chars> {
    pub inner: CharIndices<'chars>,
}

#[derive(Clone)]
#[must_use = "iterators must be used"]
pub struct PeekableSizedChars<'chars> {
    pub inner: PeekableChars<'chars>,
    pub elems_left: usize,
}

pub struct DisplayJoin<'a, K>(&'static str, &'a [K]);

impl<'chars> PeekableChars<'chars> {
    pub fn peek(&self) -> Option<char> {
        let mut copy = self.inner.clone();

        // We discard the indice here, we don't really need it
        copy.next().map(|(_, c)| c)
    }

    pub fn peek_n<const N: usize>(&self) -> Option<char> {
        let mut copy = self.inner.clone();

        for _ in 0..N {
            let _ = copy.next()?;
        }

        copy.next().map(|(_, c)| c)
    }
}

impl<'chars> Iterator for PeekableChars<'chars> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        self.inner.next().map(|(_, c)| c)
    }
}

impl<'chars> From<CharIndices<'chars>> for PeekableChars<'chars> {
    fn from(value: CharIndices<'chars>) -> Self {
        Self { inner: value }
    }
}

impl<'chars> PeekableSizedChars<'chars> {
    pub const fn new(inner: PeekableChars<'chars>, length: usize) -> Self {
        Self {
            inner,
            elems_left: length,
        }
    }
}

impl<'chars> Iterator for PeekableSizedChars<'chars> {
    type Item = char;

    #[inline]
    fn next(&mut self) -> Option<char> {
        if self.elems_left == 0 {
            return None;
        }

        self.elems_left -= 1;
        self.inner.next()
    }
}

impl<'chars> From<PeekableSizedChars<'chars>> for PeekableChars<'chars> {
    #[inline]
    fn from(value: PeekableSizedChars<'chars>) -> Self {
        value.inner
    }
}

common_fmt! {[PeekableSizedChars<'chars>] -> 'chars, f, self, {
    let raw_str = self.inner.inner.as_str();

    write!(f, "{}", &raw_str[..self.elems_left])
}}

common_fmt! {[PeekableChars<'chars>] -> 'chars, f, self, {
  write!(f, "{}", self.inner.as_str())
}}

impl<'a, K: Display> DisplayJoin<'a, K> {
    pub fn from(seperator: &'static str, elems: &'a [K]) -> DisplayJoin<'a, K> {
        Self(seperator, elems)
    }
}

impl<'a, A: Display> Display for DisplayJoin<'a, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, elem) in self.1.iter().enumerate() {
            elem.fmt(f)?;

            if i < self.1.len() - 1 {
                f.write_str(self.0)?;
            }
        }

        Ok(())
    }
}

impl<'a, A: Debug> Debug for DisplayJoin<'a, A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, elem) in self.1.iter().enumerate() {
            elem.fmt(f)?;

            if i < self.1.len() - 1 {
                f.write_str(self.0)?;
            }
        }

        Ok(())
    }
}
