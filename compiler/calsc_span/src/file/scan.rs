//!
//! Definitions related to file scanning to track things such as line starting
//! positions and more.
//!

use crate::file::SourceFile;

impl SourceFile {
    pub(crate) fn analyze_source(&mut self) {
        cfg_select! {
            all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2") => self.analyze_source_x86(),
            _ => self.analyze_source_fallback()
        }
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[cfg(target_feature = "sse2")]
    #[inline]
    pub(crate) fn analyze_source_x86(&mut self) {
        todo!()
    }

    #[inline]
    pub(crate) fn analyze_source_fallback(&mut self) {}
}
