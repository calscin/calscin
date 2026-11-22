//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

use std::{cmp, hint::unreachable_unchecked};

use calsc_utils::bits::BitField;

pub(crate) mod source;

pub use self::source::{SourcedSpan, SpanSource};

use crate::BytePos;

/// Represents a place in the code.
/// We are using a very small size to represent it (hence why we're compressing into a [`u64`]) in order to reduce the possible cost in regions such as AST.
///
/// Spans are responsible for storing the point's position as well as some potential metadata that might be relevant.
///
/// Furthermore, the current version of [`Span`] only has a single layout variant. This is because we do not have any relevant metadata to add there yet.
/// A multi-layout system has been built for [`Span`] to be used in the future.
///
/// Cloning / Copying this does not trigger anything besides the copying of the [`u64`] it contains and is thus lightweight.
///
/// # Safety
/// [`Span`] is perfectly safe as long as it is created through [`Span`] implementation methods.
///
/// Using any [`Span`] created outside of these methods is **UB** and **will** produce incoherent / invalid results.
///
/// For example, this will cause UB on most (*if not all*) interactions with the created [`Span`]:
/// ```should_panic
/// use calsc_errs::span::Span;
///
/// let inner: u64 = u64::MAX; // Junk value
///
/// // Any interaction with this value will cause UB (mainly due to messy layouts and more).
/// let span: Span = unsafe { std::mem::transmute::<u64, Span>(inner) };
/// # panic!("UB!");
/// ```
///
///
/// # Input Rules
/// Most functions that create a new [`Span`] have rules about their inputs (*notably on their bit size*) in order to allow for the layouts
/// to store everything.
///
/// You are thus advised to check the requirements given on each specific functions.
/// Most of these functions will return [`None`] given an input that do not fit their conditions and a potential panic will be explicitly documented.
///
/// # Usage
/// The [`Span`] struct provides functions to obtain most (*if not all*) of it's data, reading it manually is not recommended **at all** since
/// the layouts are subject to change.
///
/// ## Comparing
/// [`Span`] explicitly prevents implementation of [`Ord`] and [`PartialOrd`].
///
/// If you meant to compare the positions, you should compare using the [`start`](Self::start) and [`end`](Self::end) functions.
///
/// # Layout
///
/// The default and only layout is the *Zero Meta* layout ([`ZeroMetaLayoutVariant`]).
///
/// ## Zero Meta layout
///
/// The *Zero Meta* layout represents spans that do not have any metadata that differs from the *default of the metadata*.
///
/// *It is also currently used since we do not have any metadata*
///
/// The layout is as follows:
/// ```text
/// -------------------------------------------------------
/// |  Prefix (1b)  |  Len (31 bits)  |  Start (32 bits)  |
/// -------------------------------------------------------
/// ```
///
/// *Prefix* represents the prefix bit to indicate the layout (it's `1` for the *Zero Meta* layout).
/// *Len* represents the length (*in bytes*) of the span. It is also the elment that takes the cost of having *Prefix*
/// since spans with a length needing `31` bits will be extremely rare.
///
/// *Start* represents the starting *byte* indice of the span.
///
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span(pub(crate) u64);

/// A more readable version of the data contained within [`Span`].
///
/// You should not store this type (*unless absolutely needed*), instead store [`Span`].
///
/// View [`Span::data`] for more information.
///
#[derive(Debug, PartialEq)]
pub struct SpanData {
    pub len: u32,
    pub start: u32,
}

/// The kind of layout used by the given [`Span`].
///
/// This will allow in the future for [`Span`] to have multiple layouts to maximize the amount of data stored without sacrificing capacility.
///
#[derive(Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// The *Zero Meta* layout.
    ///
    /// See the *Layout* section of [`Span`] for more information.
    ZeroMeta,
}

/// The *Zero Meta* layout for [`Span`]
///
/// This mainly holds implementations to read and write within the given *layout*.
///
/// See the *Layout* section of [`Span`] for more information.
///
pub(crate) struct ZeroMetaLayoutVariant;

impl Span {
    /// Creates a new *Span* that starts at the *byte indice* (within the source) `start` and
    /// has a length of `len` (*in terms of bytes*).
    ///
    /// This function will try to use the *best effort* layout in order to reduce the need of
    /// *external allocations* (to an internet for example).
    ///
    /// Setting `len` to `0` would cause `start() == end()`.
    ///
    /// # Output
    /// This function returns [`Err`] if the Span parameters could not fit on the layouts.
    /// Furthermore, [`Err`] contains the failed layout's kind, this should usually be the *nearest* valid layout.
    ///
    /// # Examples
    /// ```
    /// use calsc_errs::BytePos;
    /// use calsc_errs::span::{Span, SpanKind::{ZeroMeta}};
    ///
    /// // Creates a span that starts at indice 0 and is of length 5.
    /// let span: Span = Span::new(0, 5).expect("Span did not fit in layout!");
    /// // This is valid because 0 and 5 obviously fit into most layouts.
    ///
    /// assert_eq!(span.kind(), ZeroMeta);
    /// assert_eq!(span.start(), BytePos(0));
    /// assert_eq!(span.end(), BytePos(5));
    /// ```
    ///
    /// ```should_panic
    /// use calsc_errs::span::{Span, SpanKind::{ZeroMeta}};
    ///
    /// // Creates a span that starts at indice 0 and is of length u32::MAX
    /// let span: Span = Span::new(0, u32::MAX).expect("Span did not fit layout!");
    /// // This is invalid and will panic because the length (u32::MAX)
    /// // do not fit into any current layouts.
    /// ```
    ///
    #[inline]
    pub const fn new(start: u32, len: u32) -> Result<Span, SpanKind> {
        ZeroMetaLayoutVariant::attempt_make(len, start)
    }

    /// Obtains the kind of layout currently used for the [`Span`].
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::{Span, SpanKind};
    ///
    /// // Creates a span that starts at indice 0 and is of length 5.
    /// let span: Span = Span::new(0, 5).expect("Span did not fit in layout!");
    ///
    /// // We obtain the layout kind used for the span
    /// let kind: SpanKind = span.kind();
    ///
    /// println!("It used layout {kind:?}");
    /// ```
    ///
    #[inline]
    pub const fn kind(self) -> SpanKind {
        if ZeroMetaLayoutVariant::PREFIX.get_from_raw_val(self.0)
            == ZeroMetaLayoutVariant::PREFIX_VAL
        {
            SpanKind::ZeroMeta
        } else {
            unsafe { unreachable_unchecked() }
        }
    }

    /// Obtains all of the data contained within the *Span* and returns it into a readable form
    /// using the [`SpanData`] struct.
    ///
    /// This struct mainly serves as an "uncompressed" [`Span`] to read it's inner data with more ease.
    ///
    /// Please note that a [`SpanData`] should never be stored when [`Span`] can be used.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::{Span, SpanData};
    ///
    /// let span_a: Span = Span::new(0, 5).expect("Did not fit in layout!");
    /// let span_b: Span = Span::new(0, 5).expect("Second did not fit in layout!");
    ///
    /// assert_eq!(span_a.data(), span_b.data())
    /// ```
    ///
    #[inline]
    pub const fn data(self) -> SpanData {
        match self.kind() {
            SpanKind::ZeroMeta => {
                let len = ZeroMetaLayoutVariant::LEN.get_from_raw_val(self.0);
                let start = ZeroMetaLayoutVariant::START.get_from_raw_val(self.0);

                SpanData { len, start }
            }
        }
    }

    /// Obtains the starting indice (*in terms of bytes within the content source*) of the Span.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::BytePos;
    /// use calsc_errs::span::Span;
    ///
    /// let span: Span = Span::new(0, 5).expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start(), BytePos(0));
    /// ```
    ///
    #[inline]
    pub const fn start(self) -> BytePos {
        BytePos(ZeroMetaLayoutVariant::START.get_from_raw_val(self.0))
    }

    /// Obtains the length (*in terms of indices*) of the Span.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::span::Span;
    ///
    /// let span: Span = Span::new(3, 12).expect("Layout did not fit!");
    ///
    /// assert_eq!(span.len(), 12);
    /// ```
    ///
    #[inline]
    pub const fn len(self) -> u32 {
        ZeroMetaLayoutVariant::LEN.get_from_raw_val(self.0)
    }

    /// Obtains the end indice (*in terms of bytes within the content source*) of the Span.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::{BytePos};
    /// use calsc_errs::span::Span;
    ///
    /// let span: Span = Span::new(12, 34).expect("Layout did not fit!");
    ///
    /// assert_eq!(span.end(), BytePos(12 + 34));
    /// ```
    ///
    #[inline(always)]
    pub const fn end(self) -> BytePos {
        BytePos(self.start().0 + self.len())
    }

    /// Obtains the position bounds of the [`Span`] as a tuple of the *start* and *end* indices.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::{BytePos};
    /// use calsc_errs::span::Span;
    ///
    /// let span: Span = Span::new(12, 34).expect("Layout did not fit!");
    ///
    /// assert_eq!(span.start_end(), (BytePos(12), BytePos(12 + 34)));
    /// ```
    ///
    #[inline(always)]
    pub const fn start_end(self) -> (BytePos, BytePos) {
        (self.start(), self.end())
    }

    /// Returns a [`Span`] that would enclose both `self` and `end`.
    ///
    /// ```text
    /// ----                        ___
    /// self random text in between end
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Output
    /// This function returns [`Err`] if the Span parameters could not fit on the layouts.
    /// Furthermore, [`Err`] contains the failed layout's kind, this should usually be the *nearest* valid layout.
    ///
    pub fn to(self, end: Span) -> Result<Span, SpanKind> {
        let start = cmp::min(self.start(), end.start());
        let len = cmp::max(self.end(), end.end()) - start;

        Span::new(start.0, len.0)
    }

    /// Returns a [`Span`] between the end of `self` to the begining of `end`.
    ///
    /// ```text
    /// ----                        ___
    /// self random text in between end
    ///     ^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Output
    /// This function returns [`Err`] if the Span parameters could not fit on the layouts.
    /// Furthermore, [`Err`] contains the failed layout's kind, this should usually be the *nearest* valid layout.
    ///
    pub fn between(self, end: Span) -> Result<Span, SpanKind> {
        let start = cmp::min(self.end(), end.end());
        let end = cmp::max(self.start(), end.start());

        let size = end.0 - start.0;

        Span::new(start.0, size)
    }

    /// Returns a [`Span`] from the begining of `self` until the begining of `end`.
    ///
    /// ```text
    /// ----                        ___
    /// self random text in between end
    /// ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    /// ```
    ///
    /// # Output
    /// This function returns [`Err`] if the Span parameters could not fit on the layouts.
    /// Furthermore, [`Err`] contains the failed layout's kind, this should usually be the *nearest* valid layout.
    ///
    pub fn until(self, end: Span) -> Result<Span, SpanKind> {
        let start = cmp::min(self.start(), end.start());
        let end = cmp::max(self.start(), end.start());

        let size = end.0 - start.0;

        Span::new(start.0, size)
    }
}

impl ZeroMetaLayoutVariant {
    /// The value of the *Prefix* for the layout.
    const PREFIX_VAL: u32 = 0b1;

    /// The bit field for the prefix.
    /// Should be common to all layouts.
    const PREFIX: BitField = BitField::first(1);

    const LEN: BitField = Self::PREFIX.below(32 - 1);
    const START: BitField = Self::LEN.below(32);

    pub const fn attempt_make(len: u32, start: u32) -> Result<Span, SpanKind> {
        if Self::LEN.too_big_mask(len) != 0 {
            return Err(SpanKind::ZeroMeta);
        }

        Ok(Span(
            Self::PREFIX.set(Self::PREFIX_VAL) | Self::LEN.set(len) | Self::START.set(start),
        ))
    }
}
