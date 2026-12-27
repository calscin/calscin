//!
//! Definitions related to file scanning to track things such as line starting
//! positions and more.
//!

use crate::{
    BytePos, FileLines,
    file::{SourceFile, SpanLine},
};

impl SourceFile {
    pub(crate) fn analyze_source(&mut self) {
        cfg_select! {
            all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2") => unsafe { analyze_source_x86(&self.contents, &mut self.lines); },
            _ => analyze_source_fallback(&self.contents, &mut self.lines, 0, self.contents.len(), 0)
        }
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[cfg(target_feature = "sse2")]
#[inline]
pub(crate) unsafe fn analyze_source_x86(contents: &str, lines: &mut FileLines) {
    #[cfg(target_arch = "x86")]
    use std::arch::x86::*;

    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    const SIZE_OF_CHUNK: usize = 16;

    let (str_chunks, chunk_tail) = contents.as_bytes().as_chunks::<SIZE_OF_CHUNK>();

    // Offset to handle cross chunks multi byte chars
    let mut multi_bytes_chunk_offset: usize = 0;

    for (chunk_idx, chunk) in str_chunks.iter().enumerate() {
        let chunk = unsafe { _mm_loadu_si128(chunk.as_ptr() as *const __m128i) };

        // Checks if there are any "multi byte" characters by checking for any < 0.
        // If the mask is 0, it means every value > 0 and thus that there are no multi byte characters here.
        // We can thus check for newlines after
        //
        // If there are some, we are forced to take the classical way
        let multibyte_test = unsafe { _mm_cmplt_epi8(chunk, _mm_set1_epi8(0)) };
        let multibyte_mask = unsafe { _mm_movemask_epi8(multibyte_test) };

        // No multi byte characters
        if multibyte_mask == 0 {
            debug_assert!(multi_bytes_chunk_offset == 0); // Shouldn't have any offset

            let newline_test = unsafe { _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'\n' as i8)) };
            let mut newline_mask = unsafe { _mm_movemask_epi8(newline_test) };

            let output_offset = chunk_idx * SIZE_OF_CHUNK + 1;

            while newline_mask != 0 {
                use crate::{BytePos, file::SpanLine};

                let index = newline_mask.trailing_zeros();

                // SAFETY: This should be assumed to be safe since files are restricted to be of less than 2^32 bytes anyway.
                let line_start_ind = index + output_offset as u32;

                lines.append_line(SpanLine {
                    start: BytePos(line_start_ind),
                });

                newline_mask &= newline_mask - 1;
            }
        } else {
            // There are some mutli byte chars within the chunk, we can't use this approach (sad)

            let scan_start = chunk_idx * SIZE_OF_CHUNK + multi_bytes_chunk_offset;

            multi_bytes_chunk_offset = analyze_source_fallback(
                contents,
                lines,
                scan_start,
                SIZE_OF_CHUNK - multi_bytes_chunk_offset,
                0,
            )
        }
    }

    // Trail processing
    let tail_start = contents.len() - chunk_tail.len() + multi_bytes_chunk_offset;
    if tail_start < contents.len() {
        analyze_source_fallback(contents, lines, tail_start, contents.len() - tail_start, 0);
    }
}

#[inline]
pub(crate) fn analyze_source_fallback(
    contents: &str,
    lines: &mut FileLines,
    start_idx: usize,
    scan_len: usize,
    output_offset: usize,
) -> usize {
    let content = &contents[start_idx..];
    let content_bytes = content.as_bytes();

    let mut idx = 0;

    while idx < scan_len {
        // SAFETY: checked from loop
        let byte = unsafe { *content_bytes.get_unchecked(idx) };

        let mut char_len = 1;

        if byte == b'\n' {
            let byte_idx = idx + start_idx + output_offset;
            lines.append_line(SpanLine {
                start: BytePos(byte_idx as u32),
            });
        } else if byte >= 128 {
            let next = content[idx..].chars().next().unwrap();
            char_len = next.len_utf8();

            assert!((2..=4).contains(&char_len));
        }

        idx += char_len;
    }

    idx - scan_len
}
