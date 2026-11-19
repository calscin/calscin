use std::num::NonZero;

/// Represents a position or a place within a span's source of content.
/// In order to avoid having to compute a lot of stuff, span positions use indexes instead of columns and lines.
/// However, they are optionally computed for rendering purporses, they mostly are not used for any "internal" work.
#[derive(Clone, Debug, Default)]
pub struct SpanPosition {
    /// The indice / index of the byte the span position is located in.
    ind: usize,

    /// The optionally computed line number.
    comp_line: Option<NonZero<usize>>,

    /// The optionally computed column number
    comp_col: Option<NonZero<usize>>,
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
    pub const fn new(
        ind: usize,
        comp_line: Option<NonZero<usize>>,
        comp_col: Option<NonZero<usize>>,
    ) -> SpanPosition {
        Self {
            ind,
            comp_line,
            comp_col,
        }
    }

    pub const fn computed(&self) -> bool {
        self.comp_line.is_some() && self.comp_col.is_some()
    }

    pub const fn ind(&self) -> usize {
        self.ind
    }

    pub const fn get_computed(&self) -> (Option<NonZero<usize>>, Option<NonZero<usize>>) {
        (self.comp_line, self.comp_col)
    }
}
