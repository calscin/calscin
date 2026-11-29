use std::{collections::HashMap, fmt::Write, hash::Hash, path::PathBuf};

use calsc_span::{BytePos, SpanContext, file_map::FileMapFileIdx};

use crate::{
    Diagnostic,
    fmt::{
        DiagnosticFormat,
        ansi::AnsiStyle,
        span::{
            annotations::{AnnotatedBoard, BlockAnnotation},
            block::{CodeBlock, PRIMARY_SPAN_UNDER, SECONDARY_SPAN_UNDER},
        },
    },
};

pub(crate) mod annotations;
pub mod block;

pub const DIAG_MESSAGE_STYLE: AnsiStyle = AnsiStyle::colorless().bold(true);

impl DiagnosticFormat for Diagnostic {
    fn diagnostic_fmt(
        &self,
        ctx: &super::DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        if let Some(code) = self.code.as_ref() {
            code.diagnostic_fmt(ctx, f)?;
        }

        if !self.messages.is_empty() {
            DIAG_MESSAGE_STYLE.start(f)?;

            if self.code.is_some() {
                f.write_str(": ")?;
            }

            f.write_str(&self.messages[0])?;
            DIAG_MESSAGE_STYLE.end(f)?;

            f.write_char('\n')?;
        }

        // Convert everything into code blocks
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };

        for primary_span in &self.spans.primary_spans {
            let mut lines: HashMap<usize, &str> = HashMap::new();
            let mut annotations: Vec<BlockAnnotation> = vec![];
            let file = span_ctx.file_map.file(primary_span.source.file_idx);

            // Primary span handling
            {
                let (line, _) = file.lines.search(primary_span.span.start()).unwrap();
                let (line_end, _) = file.lines.search(primary_span.span.end()).unwrap();

                for i in line..line_end + 1 {
                    lines.insert(i as usize, file.line_str(i as usize));
                }

                annotations.append(&mut BlockAnnotation::make_multiline_annotation(
                    primary_span.clone(),
                    self.code.clone().and_then(|f| f.level_category),
                    None,
                    PRIMARY_SPAN_UNDER,
                    ctx,
                ));
            }

            for span in self.spans.labelled_spans() {
                if primary_span.source.file_idx != span.span.source.file_idx {
                    continue;
                }

                let (line, _) = file.lines.search(span.span.span.start()).unwrap();
                let (line_end, _) = file.lines.search(span.span.span.end()).unwrap();

                for i in line..line_end + 1 {
                    lines.insert(i as usize, file.line_str(i as usize));
                }

                annotations.append(&mut BlockAnnotation::make_multiline_annotation(
                    span.span.clone(),
                    self.code.clone().and_then(|f| f.level_category),
                    Some(span.label.clone()),
                    SECONDARY_SPAN_UNDER,
                    ctx,
                ));
            }

            for span in self.spans.other_spans() {
                if primary_span.source.file_idx != span.source.file_idx {
                    continue;
                }

                let (line, _) = file.lines.search(span.span.start()).unwrap();
                let (line_end, _) = file.lines.search(span.span.end()).unwrap();

                for i in line..line_end + 1 {
                    lines.insert(i as usize, file.line_str(i as usize));
                }

                annotations.append(&mut BlockAnnotation::make_multiline_annotation(
                    span.clone(),
                    self.code.clone().and_then(|f| f.level_category),
                    None,
                    SECONDARY_SPAN_UNDER,
                    ctx,
                ));
            }

            let block = CodeBlock {
                primary_span: primary_span.clone(),
                board: AnnotatedBoard::new(
                    &lines.iter().map(|f| (*f.1, *f.0)).collect::<Vec<_>>(),
                    &annotations,
                ),
            };

            block.diagnostic_fmt(ctx, f)?;
        }

        Ok(())
    }
}
