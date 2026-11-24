use std::str::CharIndices;

use calsc_utils::str::PeekableSizedChars;

use crate::{iterator::char::LexerCharReader, tokens::escape_char_backslash};

/// Represents something that can be used to read characters and "escape" them.
pub trait EscapingCharReader {
    /// Assumes there is at least one character left within the iterator and attempts to read an escaped character.
    /// A safe version of this function would be [`Self::read_escape_opt`] since this function is unsafe.
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek (only internally, the final iterator is still moved).
    /// </div>
    ///
    /// <div class="warning">
    /// This function uses unsafe code to skip checks. Make sure there is at least one character left in the iterator, else this function results in UB.
    /// </div>
    ///
    ///
    /// # Returns
    ///
    /// The first element of the tuple is the obtained character, if the two characters can be converted into an escaped character,
    /// such char will be the escaped result. If they cannot be converted, this result will be the first char.
    ///
    /// The second element is whether any escaping happen. If the character was escaped **by the function** (wouldn't count if it was previously), then the second field
    /// would be `true`, if not: `false`.
    ///
    fn read_escape(&mut self, escaping: bool) -> (char, bool);

    /// Attempts to read a potentially escaped character. Returns [`None`] if there isn't at least one character left within the iterator.
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek (only internally, the final iterator is still moved).
    /// </div>
    ///
    /// # Returns
    /// The first element of the tuple is the obtained character, if the two characters can be converted into an escaped character,
    /// such char will be the escaped result. If they cannot be converted, this result will be the first char.
    ///
    /// The second element is whether any escaping happen. If the character was escaped **by the function** (wouldn't count if it was previously), then the second field
    /// would be `true`, if not: `false`.
    ///
    /// The tuple is wrapped within a [`Some`] if there was **at least one character left within the iterator** (regardless if character was escaped or not).
    /// If there isn't at least one character left, the function returns [`None`].
    fn read_escape_opt(&mut self, escaping: bool) -> Option<(char, bool)>;
}

impl<'contents> EscapingCharReader for LexerCharReader<'contents> {
    fn read_escape_opt(&mut self, escaping: bool) -> Option<(char, bool)> {
        let res = self.contents.inner.read_escape_opt(escaping)?;

        self.tracked_pos += 1;

        if res.1 {
            self.tracked_pos += 1; // If escaped, also skipped the escaped char
        }

        Some(res)
    }

    #[inline]
    fn read_escape(&mut self, escaping: bool) -> (char, bool) {
        unsafe { self.read_escape_opt(escaping).unwrap_unchecked() }
    }
}

impl<'a> EscapingCharReader for CharIndices<'a> {
    fn read_escape(&mut self, escaping: bool) -> (char, bool) {
        unsafe { self.read_escape_opt(escaping).unwrap_unchecked() }
    }

    fn read_escape_opt(&mut self, escaping: bool) -> Option<(char, bool)> {
        let (_, val) = self.next()?;

        if !escaping {
            Some((val, false))
        } else {
            let mut iter_clone = self.clone();

            let next_char = iter_clone.next();

            if val != '\\' || next_char.is_none() {
                return Some((val, false));
            }

            let (_, next_char) = unsafe { next_char.unwrap_unchecked() };

            let escaped = escape_char_backslash(next_char);

            if let Some(escaped) = escaped {
                *self = iter_clone;
                Some((escaped, true))
            } else {
                Some((val, false))
            }
        }
    }
}

impl<'contents> EscapingCharReader for PeekableSizedChars<'contents> {
    fn read_escape_opt(&mut self, escaping: bool) -> Option<(char, bool)> {
        match self.elems_left {
            0 => None,
            1 => {
                let val = self.inner.next()?;

                self.elems_left -= 1;

                Some((val, false))
            }
            _ => {
                let escaped = self.inner.inner.read_escape_opt(escaping)?;

                self.elems_left -= 1;

                if escaped.1 {
                    self.elems_left -= 1;
                }

                Some(escaped)
            }
        }
    }

    fn read_escape(&mut self, escaping: bool) -> (char, bool) {
        unsafe { self.read_escape_opt(escaping).unwrap_unchecked() }
    }
}
