//!
//! Crate containing the spanning system of the Calscin compiler!
//!
//! For more informations about Spans, check out [`span`].
//!
//

#![warn(missing_docs)]

use std::ops::{Add, Deref, Sub};

use file::SourceFile;
pub use file::{FileLines, FilePos};
pub use map::{SourceMap, SourceMapFileIdx};
pub use span::Span;

pub mod file;
pub mod map;
pub mod span;

/// The global context of the spanning system within the Calscin compiler.
///
/// This contains useful things such as the [`SourceMap`] (container of the contents and parsed metadata of all files).
///
#[derive(Debug)]
pub struct SpanContext {
    /// The source code map of the context.
    pub source_map: SourceMap,
}

/// Represents a read only / immutable source of [`SourceFile`].
/// This exists for the case of the lexer.
///
#[derive(Debug, Clone)]
pub enum ReadOnlySource<'a> {
    /// Uses a whole normal [`SourceMap`] as a source.
    Map(&'a SourceMap),

    /// Uses a single [`SourceFile`] as a source.
    /// Acts like a map for anything not within.
    File((SourceMapFileIdx, &'a SourceFile)),

    /// Used mainly for the global emitter
    Empty,
}

/// Represents a position in terms of *byte indices*.
/// This is usually used with `Span`. Underneath, it has the capacity of a
/// [`u32`].
///
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BytePos(pub(crate) u32);

/// A [`Span`] with a source (usually a source file map indice.)
#[derive(Debug, Clone)]
pub struct SpannedSource {
    /// The inner span.
    pub span: Span,

    /// The source
    pub source: SourceMapFileIdx,
}

impl SpannedSource {
    /// Creates a new [`SpannedSource`] based on the given `span` and `source`.
    ///
    /// # Example
    /// ```no_run
    /// use calsc_span::{Span, SpanContext, map::SourceMapFileIdx, SpannedSource};
    ///
    /// let mut ctx = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("test.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(0, 15).unwrap();
    /// let span: SpannedSource = SpannedSource::new(span, fidx);
    /// ```
    ///
    #[inline]
    pub const fn new(span: Span, source: SourceMapFileIdx) -> Self {
        Self { span, source }
    }
}

impl SpanContext {
    /// Creates a new default [`SpanContext`].
    /// By default, contexts do not have any information.
    ///
    /// # Example
    /// ```
    /// use calsc_span::SpanContext;
    ///
    /// let ctx: SpanContext = SpanContext::new();
    /// ```
    ///
    #[inline]
    pub const fn new() -> SpanContext {
        Self {
            source_map: SourceMap::new(),
        }
    }
}

impl<'a> ReadOnlySource<'a> {
    /// Obtains the [`SourceFile`] as an immutable reference stored within with the matching `idx`.
    pub fn file(&self, idx: SourceMapFileIdx) -> Option<&'a SourceFile> {
        match self {
            Self::File((inner_idx, file)) => {
                if *inner_idx != idx {
                    None
                } else {
                    Some(file)
                }
            }

            Self::Map(map) => {
                if idx.inner() < map.files.len() {
                    Some(map.file(idx))
                } else {
                    None
                }
            }
            Self::Empty => None,
        }
    }
}

impl Default for SpanContext {
    fn default() -> Self {
        Self::new()
    }
}

impl BytePos {
    /// Get the [`BytePos`] as the underlying [`u32`]
    #[inline]
    pub const fn inner(self) -> u32 {
        self.0
    }
}

impl Add for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: Self) -> BytePos {
        Self(self.0 + rhs.0)
    }
}

impl Add<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: u32) -> BytePos {
        Self(self.0 + rhs)
    }
}

impl Sub for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl Sub<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: u32) -> Self::Output {
        Self(self.0 - rhs)
    }
}

impl Deref for BytePos {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<u32> for BytePos {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
