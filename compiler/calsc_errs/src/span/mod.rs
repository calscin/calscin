//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

use calsc_utils::bits::BitField;

use crate::{BytePos, span::meta::SpanMetadata};

pub mod meta;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span(pub(crate) u64);

pub struct SpanData {
    pub len: u32,
    pub start: u32,
    pub metadata: u32,
}

pub enum SpanKind {
    InlinedMeta,
    ZeroMeta,
}

pub(crate) struct InlinedMetaLayoutLenVariant;
pub(crate) struct ZeroMetaLayoutVariant;

impl Span {
    #[inline]
    pub fn new(start: u32, len: u32, metadata: SpanMetadata) -> Option<Span> {
        if metadata == SpanMetadata::const_default() {
            ZeroMetaLayoutVariant::attempt_make(len, start)
        } else {
            InlinedMetaLayoutLenVariant::attempt_make(len, start, metadata.inlined_u32())
        }
    }

    #[inline]
    pub const fn kind(self) -> SpanKind {
        if InlinedMetaLayoutLenVariant::PREFIX.get_from_raw_val(self.0)
            == InlinedMetaLayoutLenVariant::PREFIX_VAL
        {
            SpanKind::InlinedMeta
        } else {
            SpanKind::ZeroMeta
        }
    }

    #[inline]
    pub const fn data(self) -> SpanData {
        match self.kind() {
            SpanKind::InlinedMeta => {
                let len = InlinedMetaLayoutLenVariant::LEN.get_from_raw_val(self.0);
                let start = InlinedMetaLayoutLenVariant::START.get_from_raw_val(self.0);
                let metadata = InlinedMetaLayoutLenVariant::METADATA.get_from_raw_val(self.0);

                SpanData {
                    len,
                    start,
                    metadata,
                }
            }
            SpanKind::ZeroMeta => {
                let len = ZeroMetaLayoutVariant::LEN.get_from_raw_val(self.0);
                let start = ZeroMetaLayoutVariant::START.get_from_raw_val(self.0);

                SpanData {
                    len,
                    start,
                    metadata: SpanMetadata::const_default().inlined_u32(),
                }
            }
        }
    }

    #[inline]
    pub const fn start(self) -> BytePos {
        match self.kind() {
            SpanKind::InlinedMeta => {
                BytePos(InlinedMetaLayoutLenVariant::START.get_from_raw_val(self.0))
            }
            SpanKind::ZeroMeta => BytePos(ZeroMetaLayoutVariant::START.get_from_raw_val(self.0)),
        }
    }

    #[inline]
    pub const fn len(self) -> u32 {
        match self.kind() {
            SpanKind::InlinedMeta => InlinedMetaLayoutLenVariant::LEN.get_from_raw_val(self.0),
            SpanKind::ZeroMeta => ZeroMetaLayoutVariant::LEN.get_from_raw_val(self.0),
        }
    }

    #[inline(always)]
    pub const fn end(self) -> BytePos {
        BytePos(self.start().0 + self.len())
    }

    #[inline]
    pub const fn metadata(self) -> u32 {
        match self.kind() {
            SpanKind::InlinedMeta => InlinedMetaLayoutLenVariant::METADATA.get_from_raw_val(self.0),
            SpanKind::ZeroMeta => SpanMetadata::const_default().inlined_u32(),
        }
    }
}

impl InlinedMetaLayoutLenVariant {
    const PREFIX_VAL: u32 = 0b0;

    const PREFIX: BitField = BitField::first(1);

    const LEN: BitField = Self::PREFIX.below(32 - 2); // -2 is -1 for prefix (because length is the one taking the hit), -1 for the current meta impl TODO: change to clean const for meta
    const START: BitField = Self::LEN.below(32);
    const METADATA: BitField = Self::START.below(1);

    pub const fn attempt_make(len: u32, start: u32, metadata: u32) -> Option<Span> {
        if Self::LEN.too_big_mask(len)
            | Self::START.too_big_mask(start)
            | Self::METADATA.too_big_mask(metadata)
            != 0
        {
            return None;
        }

        Some(Span(
            Self::PREFIX.set(Self::PREFIX_VAL)
                | Self::LEN.set(len)
                | Self::START.set(start)
                | Self::METADATA.set(metadata),
        ))
    }
}

impl ZeroMetaLayoutVariant {
    const PREFIX_VAL: u32 = 0b1;
    const PREFIX: BitField = BitField::first(1);

    const LEN: BitField = Self::PREFIX.below(32 - 1);
    const START: BitField = Self::LEN.below(32);

    pub const fn attempt_make(len: u32, start: u32) -> Option<Span> {
        if Self::LEN.too_big_mask(len) != 0 {
            return None;
        }

        Some(Span(
            Self::PREFIX.set(Self::PREFIX_VAL) | Self::LEN.set(len) | Self::START.set(start),
        ))
    }
}
