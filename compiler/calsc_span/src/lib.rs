pub mod file;
pub mod file_map;
pub mod pos;
pub mod source;
pub mod span;

pub use pos::BytePos;

use crate::file_map::FileMap;

pub struct SpanContext {
    pub file_map: FileMap,
}

impl SpanContext {
    #[inline]
    pub const fn new() -> Self {
        Self {
            file_map: FileMap::new(),
        }
    }
}
