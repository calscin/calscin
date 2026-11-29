use std::{collections::HashMap, hash::Hash, path::PathBuf};

use calsc_span::{BytePos, SpanContext, file_map::FileMapFileIdx};

use crate::{
    Diagnostic,
    fmt::{
        DiagnosticFormat,
        ansi::AnsiStyle,
        span::{annotations::BlockAnnotation, block::CodeBlock},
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
        }

        // Convert everything into code blocks

        let mut file_to_block_map: HashMap<FileMapFileIdx, CodeBlock> = HashMap::new();
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };

        for primary_span in &self.spans.primary_spans {
            let span_file = span_ctx.file_map.file(primary_span.source.file_idx);

            let (start_line, _) = span_file
                .lines
                .search(primary_span.span.start())
                .expect("Span doesn't refer to any non-empty file!");
            let (end_line, _) = span_file
                .lines
                .search(primary_span.span.end())
                .expect("Span doesn't refer to any non-empty file!");

            // Create annotations for full lines
            for i in start_line + 1..end_line {
                let line_start = span_file.lines.line_start(i).unwrap_or(BytePos(0)).0 as usize;
                let line_end = span_file
                    .lines
                    .line_end(i)
                    .unwrap_or(BytePos(span_file.contents.len() as u32))
                    .0 as usize;
            }

            let mut block = CodeBlock::new(primary_span.clone());
            block.annotate_line(primary_span.span, annotation);

            file_to_block_map.insert(primary_span.source.file_idx, block);
        }

        for labelled_span in &self.spans.labelled_spans {
            let block = file_to_block_map.get_mut(&labelled_span.span.source.file_idx);

            if let Some(block) = block {
            } else {
                continue; // This span doesn't belong to anything somehow?
            }
        }

        Ok(())
    }
}
