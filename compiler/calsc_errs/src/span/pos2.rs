use std::num::NonZero;

/// Represents a position or a place within a span's source of content.
/// In order to avoid having to compute a lot of stuff, span positions use indexes instead of columns and lines.
/// However, they are optionally computed for rendering purporses, they mostly are not used for any "internal" work.
#[derive(Clone, Debug, Default)]
pub struct SpanPosition {
    /// The indice / index of the byte the span position is located in.
    ind: usize,

    /// The optionally computed position.
    /// 0: Line number
    /// 1: Column number
    ///
    /// This is mostly used for rendering purposes and no actual computation.
    comp_pos: Option<(NonZero<usize>, NonZero<usize>)>,
}

/// Represents a "broad location" of a span rather than a specific point. Most notably it presents the "area" of a Diag rather than just it's start position.
///
/// These bounds can be in various modes, in order to allow for extensive diagnostics.
/// For example, you can enforce that the bound is the entirety of the source (with [`All`](Self::All)) before or a after a point, between two points, or nothing at all!
///
#[derive(Clone, Debug)]
pub enum SpanPositionBounds {
    /// Represents a position bound that is the entirety of the source.
    All,

    /// Represents a position bound that is everything *before* the given point (itself included).
    Before(SpanPosition),

    /// Represents a position bound that is everything *after* the given point (itself included).
    After(SpanPosition),

    /// Represents a position bound that is everything *between* the two points (themselves included).
    Between(SpanPosition, SpanPosition),

    /// Represents a position bound that is nothing of the source.
    Nothing,
}

impl SpanPosition {
    #[inline]
    pub const fn new(
        ind: usize,
        comp_pos: Option<(NonZero<usize>, NonZero<usize>)>,
    ) -> SpanPosition {
        Self { ind, comp_pos }
    }

    #[inline]
    pub const fn computed(&self) -> bool {
        self.comp_pos.is_some()
    }

    #[inline]
    pub const fn ind(&self) -> usize {
        self.ind
    }

    #[inline]
    pub const fn get_computed(&self) -> Option<(NonZero<usize>, NonZero<usize>)> {
        self.comp_pos
    }
}
