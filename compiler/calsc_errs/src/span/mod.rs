//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

pub mod pos;

#[derive(Clone, Debug)]
pub enum SpanContentSource<'a> {
    File(&'a str),
    Content(&'a str),
}
