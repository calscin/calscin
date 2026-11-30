use std::mem;

use crate::{
    BytePos,
    span::layout::{SpanLayout, ZeroMetaLayoutVariant},
};

pub mod layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Span(pub(crate) u64);

impl Span {
    #[inline(always)]
    pub const fn new(start: u32, len: u32) -> Option<Span> {
        SpanLayout::attempt_make(start, len)
    }

    #[inline]
    pub const fn from_start_end(mut start: u32, mut end: u32) -> Option<Span> {
        if start > end {
            mem::swap(&mut start, &mut end);
        }

        let len = end - start;
        Self::new(start, len)
    }

    #[inline]
    pub const fn layout(&self) -> SpanLayout {
        if ZeroMetaLayoutVariant::PREFIX.get_from_raw_val(self.0)
            == ZeroMetaLayoutVariant::PREFIX_VAL
        {
            SpanLayout::ZeroMeta
        } else {
            unreachable!(); // We only have layout right now, prefix not matching means that the object was created without the proper methods -> UB.
        }
    }

    #[inline]
    pub const fn start(self) -> BytePos {
        match self.layout() {
            // Avoid using `.into()` here to preserve const compatibility on stable.
            SpanLayout::ZeroMeta => BytePos(ZeroMetaLayoutVariant::read_start(self.0)),
        }
    }

    #[inline]
    pub const fn len(self) -> u32 {
        match self.layout() {
            SpanLayout::ZeroMeta => ZeroMetaLayoutVariant::read_len(self.0),
        }
    }

    #[inline]
    pub const fn end(self) -> BytePos {
        // Avoid the nightly feature requirement for const `+` operator for BytePos.
        BytePos(self.start().0 + self.len())
    }

    #[inline(always)]
    pub const fn with_start(self, start: BytePos) -> Option<Span> {
        Self::new(start.0, self.len())
    }

    #[inline(always)]
    pub const fn with_len(self, len: BytePos) -> Option<Span> {
        Self::new(self.start().0, len.0)
    }
}

impl Span {
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub const fn contains(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 <= other.start().0 && self.end().0 >= other.end().0
    }

    #[inline]
    pub const fn overlaps(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 < other.end().0 && other.start().0 < self.end().0
    }

    #[inline]
    pub const fn overlaps_or_adjacent(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 <= other.end().0 && other.start().0 <= self.end().0
    }

    // Returns (self, self) when splitting was too big
    #[inline]
    pub const fn split_at(self, idx: u32) -> (Span, Span) {
        debug_assert!(idx <= self.len());

        let split_pos = self.start().0 + idx;

        let first = Span::from_start_end(self.start().0, split_pos).unwrap(); // This should be be fine since `first len <= self len`.
        let second = Span::from_start_end(split_pos, self.end().0).unwrap(); // This should be fine since `second len <= self len`.

        (first, second)
    }
}
