#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanMetadata {
    /// Layout Bits = 1
    generated: bool,
}

impl SpanMetadata {
    pub const fn inlined_u32(self) -> u32 {
        self.generated as u32
    }

    pub const fn const_default() -> SpanMetadata {
        SpanMetadata { generated: false }
    }
}

impl Default for SpanMetadata {
    fn default() -> Self {
        Self::const_default()
    }
}
