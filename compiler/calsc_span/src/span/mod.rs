//!
//! Definitions related to spans.
//! Spans are information about an object's location within a file (usually a *lexered file*)
//!

use std::mem;

use layout::SmallFileLayoutLenVariant;

use crate::{BytePos, SourceMapFileIdx, span::layout::SpanLayout};

pub mod layout;

/// # Span
/// Represents a place within a file (*usually a lexered one*).
/// This intentionally uses a very small type to store it's data ([`u64`]) in order to be scalable on steps like the *AST*.
///
/// Spans are mostly used to store an element (*like a token or AST node*) begining (in terms of byte indice)
/// and it's size within the given file / contents. They may also contain niche metadata about their place or how
/// they were created (if they were).
///
/// ## Layout
/// [`Span`] uses a layout system to effieciently store data within it, trying to avoid using *interners* as much
/// as possible. It uses the [`BitField`](calsc_utils::bitfield::BitField) utility to achieve this.
///
/// See [`SpanLayout`] for more details.
///
/// ## Safety
/// *Spans* are relatively safe to use as long as layout constraints are followed.
/// These constraints are usually enforced by most [`Span`] implemented functions.
///
/// Such functions might return a [`None`] if the input do not fit any layout
/// or are straight up invalid. Furthermore, most have a tolerance for *min, max* / *start, end* misordering.
///
///
/// Creating a [`Span`] from a *junk* value immediately causes **UB**
/// (*notably because the layout cannot be read*). For instance, this will cause UB:
/// ```should_panic
/// use calsc_span::span::Span;
///
/// let inner: u64 = u64::MAX; // Junk
///
/// let span: Span = unsafe {
///     std::mem::transmute::<u64, Span>(inner)
/// }; // Immediate UB.
/// # panic!("")
/// ```
///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Span(pub(crate) u64);

impl Span {
    /// Creates a new [`Span`] that starts at the *byte indice* (within the source) `start`
    /// with a size (counted in *byte indices*) `len`.
    ///
    /// This function will try to use the *best effort* layout in order to reduce the need
    /// of *interners*.
    ///
    /// # Output
    /// This function returns [`None`] if the Span parameters could not fit any layout.
    ///
    /// # Examples
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::BytePos;
    /// use calsc_span::span::Span;
    /// use calsc_span::span::layout::SpanLayout;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(0, 5, fidx)
    ///     .expect("Span did not fit in layout!");
    ///
    /// assert_eq!(span.layout(), SpanLayout::ZeroMeta);
    /// assert_eq!(span.start(), 0.into());
    /// assert_eq!(span.end(), 5.into());
    /// assert_eq!(span.len(), 5);
    /// assert_eq!(span.source(), fidx);
    /// ```
    ///
    /// ```should_panic
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// // This is obviously too big and will panic.
    /// let span: Span = Span::new(0, u32::MAX, fidx)
    ///     .expect("Span did not fit layout!");
    /// ```
    ///
    #[inline(always)]
    pub const fn new(start: u32, len: u32, source: SourceMapFileIdx) -> Option<Span> {
        SpanLayout::attempt_make(start, len, source)
    }

    /// A variant of [`Span::new`] that takes a *start indice* and an *end indice* instead
    /// of a *start indice* and a *length*.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::BytePos;
    /// use calsc_span::span::Span;
    /// use calsc_span::span::layout::SpanLayout;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// // Matches from indice 2 to 5
    /// let span: Span = Span::from_start_end(2, 5, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start(), 2.into());
    /// assert_eq!(span.end(), 5.into());
    /// assert_eq!(span.layout(), SpanLayout::ZeroMeta);
    /// ```
    ///
    #[inline]
    pub const fn from_start_end(
        mut start: u32,
        mut end: u32,
        source: SourceMapFileIdx,
    ) -> Option<Span> {
        if start > end {
            mem::swap(&mut start, &mut end);
        }

        let len = end - start;
        Self::new(start, len, source)
    }

    /// Obtain the Span layout currently used by the Span as an [`SpanLayout`].
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    /// use calsc_span::span::layout::SpanLayout;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 9, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.layout(), SpanLayout::ZeroMeta);
    /// ```
    ///
    #[inline]
    pub const fn layout(&self) -> SpanLayout {
        if SmallFileLayoutLenVariant::PREFIX.get_from_raw_val(self.0)
            == SmallFileLayoutLenVariant::PREFIX_VAL
        {
            SpanLayout::ZeroMeta
        } else {
            unreachable!(); // We only have layout right now, prefix not matching means that the object was created without the proper methods -> UB.
        }
    }

    /// Obtains the starting indice of the Span as an [`BytePos`].
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(12, 5, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start(), 12.into());
    /// ```
    ///
    #[inline]
    pub const fn start(self) -> BytePos {
        match self.layout() {
            // Avoid using `.into()` here to preserve const compatibility on stable.
            SpanLayout::ZeroMeta => BytePos(SmallFileLayoutLenVariant::read_start(self.0)),
        }
    }

    /// Obtains the length (*in indices*) of the Span.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 5, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.len(), 5);
    /// ```
    ///
    #[inline]
    pub const fn len(self) -> u32 {
        match self.layout() {
            SpanLayout::ZeroMeta => SmallFileLayoutLenVariant::read_len(self.0),
        }
    }

    /// Obtains the end indice of the Span as a [`BytePos`].
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    /// use calsc_span::BytePos;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 25, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.end(), 26.into());
    /// ```
    ///
    #[inline]
    pub const fn end(self) -> BytePos {
        // Avoid the nightly feature requirement for const `+` operator for BytePos.
        BytePos(self.start().0 + self.len())
    }

    /// Obtains the source file indice (*within the map*) as a [`SourceMapFileIdx`].
    ///
    /// # Example
    /// ```
    /// use calsc_span::span::Span;
    /// use calsc_span::SourceMapFileIdx;
    ///
    /// # let f_idx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 25, f_idx)
    ///      .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.source(), f_idx);
    /// ```
    ///
    #[inline]
    pub const fn source(self) -> SourceMapFileIdx {
        match self.layout() {
            SpanLayout::ZeroMeta => SmallFileLayoutLenVariant::read_source(self.0),
        }
    }

    /// Makes a new [`Span`] identical to this one besides a different
    /// starting indice (said new indice being `start`).
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 5, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start(), 1.into());
    /// assert_eq!(span.len(), 5);
    ///
    /// let new_span = span.with_start(2.into())
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(new_span.start(), 2.into());
    /// assert_eq!(new_span.len(), 5);
    /// ```
    ///
    #[inline(always)]
    pub const fn with_start(self, start: BytePos) -> Option<Span> {
        Self::new(start.0, self.len(), self.source())
    }

    /// Makes a new [`Span`] identical to this one besides a different length (said new length being `len`).
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(1, 5, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start(), 1.into());
    /// assert_eq!(span.len(), 5);
    ///
    /// let new_span = span.with_len(2.into())
    ///     .expect("Layout did not fit!");
    ///
    /// assert_eq!(new_span.start(), 1.into());
    /// assert_eq!(new_span.len(), 2);
    /// ```
    ///
    #[inline(always)]
    pub const fn with_len(self, len: BytePos) -> Option<Span> {
        Self::new(self.start().0, len.0, self.source())
    }
}

impl Span {
    /// Checks if the Span is empty / Zero-sized span.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(5, 0, fidx)
    ///     .expect("Layout did not fit!");
    ///
    /// assert!(span.is_empty());
    /// ```
    ///
    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Checks if the entirety of the `other` Span is contained within the Span.
    ///
    /// For example,
    /// ```text
    ///                 other
    ///        _______________________
    /// abcdef placeholder placeholder text
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    ///                 self
    /// ```
    /// then `self` contains `other`
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let self_span: Span = Span::new(0, 35, fidx)
    ///     .expect("Did not fit!");
    ///
    /// let other_span: Span = Span::new(7, 23, fidx)
    ///     .expect("Did not fit!");
    ///
    /// assert!(self_span.contains(other_span));
    /// ```
    ///
    #[inline]
    pub const fn contains(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 <= other.start().0 && self.end().0 >= other.end().0
    }

    /// Checks if the `other` Span overlaps with the Span.
    ///
    /// For example,
    /// ```text
    ///            other
    ///        ___________
    /// abcdef placeholder placeholder text
    /// ^^^^^^^^
    ///   self
    /// ```
    /// then `other` overlaps `self`.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let self_span: Span = Span::new(0, 9, fidx)
    ///     .expect("Did not fit!");
    ///
    /// let other_span: Span = Span::new(8, 11, fidx)
    ///     .expect("Did not fit!");
    ///
    /// assert!(self_span.overlaps(other_span));
    /// ```
    ///
    #[inline]
    pub const fn overlaps(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 < other.end().0 && other.start().0 < self.end().0
    }

    /// Checks if the `other` Span overlaps or is adjacent.
    ///
    /// For example,
    /// ```text
    ///            other
    ///        ___________
    /// abcdef placeholder placeholder text
    /// ^^^^^^^
    ///   self
    /// ```
    /// then `other` overlaps `self` or is adjacent to it.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let self_span: Span = Span::new(0, 7, fidx)
    ///     .expect("Did not fit!");
    ///
    /// let other_span: Span = Span::new(7, 11, fidx)
    ///     .expect("Did not fit!");
    ///
    /// assert!(self_span.overlaps_or_adjacent(other_span));
    /// ```
    ///
    #[inline]
    pub const fn overlaps_or_adjacent(self, other: Span) -> bool {
        // Use `.0` to avoid const stable requirements
        self.start().0 <= other.end().0 && other.start().0 <= self.end().0
    }

    /// Splits the [`Span`] into two smaller Spans at the given `idx` indice.
    ///
    /// This function will panic if `idx >= self.len()`.
    ///
    /// # Example
    /// ```
    /// # use calsc_span::SourceMapFileIdx;
    /// use calsc_span::span::Span;
    ///
    /// # let fidx = unsafe { SourceMapFileIdx::from(0) };
    ///
    /// let span: Span = Span::new(0, 12, fidx)
    ///      .expect("Did not fit!");
    ///
    /// let (first_span, second_span) = span.split_at(5);
    ///
    /// assert_eq!(first_span.start(), 0.into());
    /// assert_eq!(first_span.end(), 5.into());
    ///
    /// assert_eq!(second_span.start(), 5.into());
    /// assert_eq!(second_span.end(), 12.into());
    /// ```
    ///
    #[inline]
    pub const fn split_at(self, idx: u32) -> (Span, Span) {
        debug_assert!(idx <= self.len());

        let split_pos = self.start().0 + idx;

        let first = Span::from_start_end(self.start().0, split_pos, self.source()).unwrap(); // This should be be fine since `first len <= self len`.
        let second = Span::from_start_end(split_pos, self.end().0, self.source()).unwrap(); // This should be fine since `second len <= self len`.

        (first, second)
    }
}
