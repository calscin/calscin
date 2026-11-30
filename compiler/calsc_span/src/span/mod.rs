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
}
