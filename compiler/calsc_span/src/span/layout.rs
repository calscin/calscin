use calsc_utils::bitfield::BitField;

use crate::span::Span;

#[derive(Debug, PartialEq)]
pub enum SpanLayout {
    ZeroMeta,
}

pub(crate) struct ZeroMetaLayoutVariant;

impl SpanLayout {
    #[inline(always)] // We strictly enforce inlining because we only have one layout.
    pub const fn attempt_make(start: u32, len: u32) -> Option<Span> {
        ZeroMetaLayoutVariant::new(len, start)
    }
}

impl ZeroMetaLayoutVariant {
    pub(crate) const PREFIX_VAL: u32 = 0b1;

    pub(crate) const PREFIX: BitField = BitField::first(1);

    pub(crate) const LEN: BitField = Self::PREFIX.below(32 - 1);
    pub(crate) const START: BitField = Self::LEN.below(32);

    #[inline]
    pub const fn new(len: u32, start: u32) -> Option<Span> {
        if Self::LEN.toobig_mask(len) != 0 {
            return None;
        }

        let span_inner =
            Self::PREFIX.set(Self::PREFIX_VAL) | Self::LEN.set(len) | Self::START.set(start);

        Some(Span(span_inner))
    }

    #[inline(always)]
    pub const fn read_len(span_inner: u64) -> u32 {
        Self::LEN.get_from_raw_val(span_inner)
    }

    #[inline(always)]
    pub const fn read_start(span_inner: u64) -> u32 {
        Self::START.get_from_raw_val(span_inner)
    }
}
