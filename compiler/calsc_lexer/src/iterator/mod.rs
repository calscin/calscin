//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use std::ptr::NonNull;

use calsc_errs::{
    Diagnostic, DiagnosticCode, DiagnosticEmitContext, Level, diags::span::LabelledSpan, emit,
};
use calsc_span::{
    BytePos, SpanContext,
    file::lines::{FileLines, SpannedLine},
    file_map::FileMapFileIdx,
    source::{SourcedSpan, SpanSource},
};

use crate::{LexerContext, tokens::Token};

pub mod char;
pub mod point;
pub mod pure;
pub mod traits;

pub use pure::PureTokenIterator;
pub use traits::EscapingCharReader;

pub struct TokenIterator<'tokens, 'ctx> {
    pub pure_iter: PureTokenIterator<'tokens>,
    pub spanned_line_vec: &'ctx mut FileLines,

    pub file_idx: FileMapFileIdx,

    /// Pointer to the SpanContext for diagnostic purposes.
    /// We force NonNull to try to make this safer.
    /// This is there because the TokenIterator already borrows file_map
    /// and stuff.
    ///
    /// # Safety
    /// This should be relatively safe since the [`SpanContext`] owns
    /// the mutable reference of the field `spanned_line_vec` of lifetime `'ctx`
    /// and the char iter of the field `pure_iter` of lifetime `'tokens`.
    ///
    /// This enforces that `spanned_ctx` is available for the lifetimes `'ctx` and `'tokens`
    ///
    pub(crate) spanned_ctx: NonNull<SpanContext>,
}

impl<'tokens, 'ctx> TokenIterator<'tokens, 'ctx> {
    pub fn new(ctx: LexerContext<'tokens, 'ctx>) -> TokenIterator<'tokens, 'ctx> {
        Self {
            pure_iter: PureTokenIterator::new(ctx.contents.char_indices()),
            spanned_line_vec: ctx.spanned_line_vec,
            spanned_ctx: ctx.span_ctx,
            file_idx: ctx.file_idx,
        }
    }
}

impl<'tokens, 'ctx> Iterator for TokenIterator<'tokens, 'ctx> {
    type Item = Token<'tokens>;

    fn next(&mut self) -> Option<Token<'tokens>> {
        let tok = self.pure_iter.next();

        let mut diag = Diagnostic::new(
            Some(DiagnosticCode::new_level(123, Level::Bug)),
            vec!["Found token!! no!".to_string()],
        );

        if let Some(tok) = tok.as_ref() {
            let primary_span = SourcedSpan {
                span: tok.span,
                source: SpanSource {
                    file_idx: self.file_idx,
                },
            };

            diag.spans.push_primary_span(primary_span.clone());
            diag.spans.push_labelled_span(LabelledSpan {
                span: primary_span.clone(),
                label: "uwu".to_string(),
            });
        }

        emit!(
            diag,
            &DiagnosticEmitContext {
                spans: self.spanned_ctx.clone()
            }
        );

        self.pure_iter.next()
    }
}
