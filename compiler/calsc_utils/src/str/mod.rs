//! # String Utilities
//! Utilities related to strings and text.

use std::{
    fmt::{Debug, Display},
    str::CharIndices,
};

use crate::common_fmt;

pub fn split_at_len<'a>(str: &'a str, split_len: usize) -> Vec<&'a str> {
    let mut splits = Vec::with_capacity(str.len() / split_len + 1);
    let mut leftover = str.len();

    while leftover > 0 {
        let offset_from_start = str.len() - leftover;
        let leftover_to_apply = leftover.max(split_len);

        splits.push(&str[offset_from_start..offset_from_start + leftover_to_apply]);
        leftover -= leftover_to_apply;
    }

    splits
}

/// Allows [`Chars`] to be peekable by cloning cheap copies of the char iterator.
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

impl<'chars> PeekableChars<'chars> {
    pub fn peek(&self) -> Option<char> {
        let mut copy = self.inner.clone();
        let (_, char) = copy.next()?;

        Some(char)
    }

    pub fn peek_n<const N: usize>(&self) -> Option<char> {
        let mut copy = self.inner.clone();

        for _ in 0..N {
            if copy.next().is_none() {
                return None;
            }
        }

        let (_, char) = copy.next()?;
        Some(char)
    }

    pub fn offset(&self) -> usize {
        self.inner.offset()
    }
}

impl<'chars> Iterator for PeekableChars<'chars> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        let (_, char) = self.inner.next()?;

        Some(char)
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
