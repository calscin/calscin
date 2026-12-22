//!
//! The layouts used for storing data within the [`Span`] struct.
//!
//! The different layouts are each differenciated by a unique *prefix*. Furthermore,
//! a *name-friendly* enum serves as a *layout kind* ([`SpanLayout`]).
//!
//! Look up at the individual layouts for more information on their structure.
//!
//! Here's the list of all available layouts:
//! - (Prefix: `0b1`) [`ZeroMetaLayoutVariant`] (also [`SpanLayout::ZeroMeta`]) represents a [`Span`] without any metadata that differs from the default / common case.
//!
//! It is notably useful to store large sizes or start indices.
//!
//! The convention is usually to place the prefix field at the start of each layout.
//! Currently the prefix is represented as `1` bit.
//!

use crate::span::Span;
use calsc_utils::bitfield::BitField;

/// Friendly enum to identify the different layouts a [`Span`] can use.
#[derive(Debug, PartialEq)]
pub enum SpanLayout {
    /// The *Zero-Metadata* layout.
    ///
    /// This layout is used when the Span doesn't contain any metadata that diverges from the default / common case.
    ///
    /// It is implemented under [`ZeroMetaLayoutVariant`].
    ///
    ZeroMeta,
}

/// The *Zero-Metadata* layout.
///
/// The Zero-Metadata layout is the ideal layout for most common Spans as it allows for close-to ideal
/// maximum bounds for the starting indice and size (`32` bits for the starting indice and `31` for the size)!
///
/// The layout can be represented as such:
/// ```text
/// -----------------------------------------------------------
/// |  PREFIX (1 bit)  |  Len  (31 bits)  |  Start (32 bits)  |
/// -----------------------------------------------------------
/// ```
///
pub(crate) struct ZeroMetaLayoutVariant;

impl SpanLayout {
    /// Attempts creating a [`Span`] with the *best effort* layout for the given Span data.
    ///
    /// This is directly used by [`Span::new`] it's documentation is thus
    /// essentially equivalent.
    ///
    /// # Example
    /// ```
    /// use calsc_span::BytePos;
    /// use calsc_span::span::Span;
    /// use calsc_span::span::layout::SpanLayout;
    ///
    /// let span: Span = SpanLayout::attempt_make(0, 5)
    ///    .expect("Span did not fit in layout!");
    ///
    /// assert_eq!(span.layout(), SpanLayout::ZeroMeta);
    /// assert_eq!(span.start(), 0.into());
    /// assert_eq!(span.end(), 5.into());
    /// assert_eq!(span.len(), 5);
    /// ```
    ///
    #[inline(always)] // We strictly enforce inlining because we only have one layout.
    pub const fn attempt_make(start: u32, len: u32) -> Option<Span> {
        ZeroMetaLayoutVariant::try_new(len, start)
    }
}

impl ZeroMetaLayoutVariant {
    pub(crate) const PREFIX_VAL: u32 = 0b1;

    pub(crate) const PREFIX: BitField = BitField::first(1);

    pub(crate) const LEN: BitField = Self::PREFIX.below(32 - 1);
    pub(crate) const START: BitField = Self::LEN.below(32);

    /// Attempts creating a new [`Span`] strictly using only the *Zero-Metadata* layout.
    ///
    /// See [`ZeroMetaLayoutVariant`] for layout details.
    ///
    #[inline]
    pub const fn try_new(len: u32, start: u32) -> Option<Span> {
        if Self::LEN.toobig_mask(len) != 0 {
            return None;
        }

        let span_inner =
            Self::PREFIX.set(Self::PREFIX_VAL) | Self::LEN.set(len) | Self::START.set(start);

        Some(Span(span_inner))
    }

    /// Reads the length of the span assuming a *Zero-Metadata* layout.
    ///
    /// See [`ZeroMetaLayoutVariant`] for layout details.
    ///
    #[inline(always)]
    pub const fn read_len(span_inner: u64) -> u32 {
        Self::LEN.get_from_raw_val(span_inner)
    }

    /// Reads the start indice of the span assuming a *Zero-Metadata* layout.
    ///
    /// See [`ZeroMetaLayoutVariant`] for layout details.
    ///
    #[inline(always)]
    pub const fn read_start(span_inner: u64) -> u32 {
        Self::START.get_from_raw_val(span_inner)
    }
}
