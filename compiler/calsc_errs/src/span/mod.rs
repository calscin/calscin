//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

use std::path::Path;

pub mod pos;

#[derive(Clone, Debug)]
pub enum SpanContentSource<'a> {
    File(&'a Path),
    Content(&'a str),
}
