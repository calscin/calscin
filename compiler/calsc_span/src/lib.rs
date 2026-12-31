//!
//! Crate containing the spanning system of the Calscin compiler!
//!
//! For more informations about Spans, check out [`span`].
//!
//

#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]

use std::ops::{Add, Deref, Sub};

pub use file::{FileLines, FilePos, SourceFile};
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

/// Represents a position in terms of *byte indices*.
/// This is usually used with `Span`. Underneath, it has the capacity of a
/// [`u32`].
///
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BytePos(pub(crate) u32);

/// A [`Span`] with a source (usually a source file map indice.)
#[derive(Debug, Clone)]
#[deprecated = "Span contains sources already"]
pub struct SpannedSource {
    /// The inner span.
    pub span: Span,

    /// The source
    pub source: SourceMapFileIdx,
}

/// Represents a source of [`SourceFile`] that you can only read to.
/// This exists mostly to allow the lexer to use traditional *Spanned* APIs (such as Diagnostics) even though the Lexer only has access to it's own file
/// (such behavior might be relayed onto the AST too!).
///
/// A source can be one of follows:
/// - An entire [`SourceMap`] (borrowed immutably for `'a`)
/// - A single [`SourceFile`] (borrowed immutably for `'a`)
/// - Nothing
///
#[derive(Clone)]
pub enum ReadSource<'a> {
    /// An entire [`SourceMap`]
    Map(&'a SourceMap),

    /// The source is a single [`SourceFile`]
    File(&'a SourceFile),

    /// The source is nothing
    Empty,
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

impl<'a> ReadSource<'a> {
    /// An empty [`ReadSource`], is literally [`ReadSource::Empty`].
    pub const EMPTY: ReadSource<'static> = ReadSource::Empty;

    /// Creates a [`ReadSource`] from the given [`SourceMap`] reference.
    pub const fn from_map(map: &'a SourceMap) -> ReadSource<'a> {
        Self::Map(map)
    }

    /// Creates a [`ReadSource`] from the given singular [`SourceFile`] reference.
    pub const fn from_file(file: &'a SourceFile) -> ReadSource<'a> {
        Self::File(file)
    }

    /// Uses the source to find a [`SourceFile`] contained within it that **has the index `file_idx`**.
    ///
    /// A map source will behave like a map, returning [`Some`] if `f_idx` is a valid index, [`None`] if not.
    /// A file source will only return [`Some`] if the contained file matches the given `f_idx`.
    /// An empty source always returns [`None`].
    ///
    pub fn file(&'a self, file_idx: SourceMapFileIdx) -> Option<&'a SourceFile> {
        match self {
            Self::Map(map) => map.files.get(file_idx.into_usize()),
            Self::File(file) => {
                if file.file_idx == file_idx {
                    Some(file)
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
