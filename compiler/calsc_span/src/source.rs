use crate::{file_map::FileMapFileIdx, span::Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanSource {
    pub file_idx: FileMapFileIdx,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcedSpan {
    pub span: Span,
    pub source: SpanSource,
}
