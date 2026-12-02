use std::str::CharIndices;

use calsc_span::Span;
use calsc_utils::str::{PeekableChars, PeekableSizedChars};

use crate::{
    iterator::LexerPos,
    tokens::{Token, TokenKind, escape_char_backslash},
};

/// The reader used to read characters given to the lexer.
/// This is essentially a wrapper of [`Chars`] (however uses [`PeekableChars`] to allow peeking) with
/// additionally stored metadata.
///
/// The lifetime `'contents` represents the validity of the char iterator. Thus the reader can only be used as long as the [`Chars`] iterator
/// is within scope.
///
/// This iterator can cheaply be cloned and doesn't require any additional heap allocations.
///
/// The char reader can be construfcted with a [`Chars`] iterator using the [`LexerCharReader::new`] function.
///
/// # Example
/// Assuming we want to create a reader for the contents of the file `helloworld.txt`, such thing can be done as follows:
/// ```no_run
/// use std::fs;
/// use std::str::CharIndices;
/// use calsc_lexer::iterator::char::LexerCharReader;
///
/// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
/// let file_chars: CharIndices<'_> = file_contents.char_indices();
///
/// let char_reader: LexerCharReader<'_> = LexerCharReader::new(file_chars);
/// ```
///
#[derive(Clone)]
pub struct LexerCharReader<'contents> {
    /// The tracked position indice of the current element within the iterator.
    /// Note that this field is only incremented when using the functions on [`Self`], it is thus recommended to do so.
    #[deprecated]
    tracked_pos: usize,

    /// The last indice where there was a space.
    /// This indice is mainly used for parsing purposes (like determining if there was a space before a token).
    last_spacing_pos: usize,

    /// The *inner* character iterator of the reader.
    contents: PeekableChars<'contents>,
}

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

impl<'contents> LexerCharReader<'contents> {
    /// Creates a new char reader using the provided char iterator.
    ///
    /// The char reader is only valid when the char iterator is in scope.
    ///
    ///
    /// # Example
    /// ```no_run
    /// use std::fs;
    /// use std::str::CharIndices;
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
    /// let file_chars: CharIndices = file_contents.char_indices();
    ///
    /// let char_reader: LexerCharReader = LexerCharReader::new(file_chars);
    /// # }
    /// ```
    ///
    pub fn new(chars: CharIndices<'contents>) -> Self {
        Self {
            tracked_pos: 0,
            last_spacing_pos: 0,
            contents: chars.into(),
        }
    }

    /// Determines if there is a next character to read.
    /// This function directly uses the iterator to determine such presence, the tracked position is not used.
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek (through a PeekableChars function).
    /// </div>
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    /// #
    /// assert!(reader.can_read());
    /// # }
    /// ```
    ///
    pub fn can_read(&self) -> bool {
        self.contents.peek().is_some()
    }

    /// A version of [`Self::can_read`] that checks if a given amount (`N`) of characters are there to be read.
    /// This function directly uses the iterator to determine such presence, the tracked position is not used.
    ///
    /// Using a constant `N` to represent the character amount here is intentional and allows the compiler to optimize better and prevents
    /// unecessary complex lexer parsing.
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek (through a PeekableChars function).
    /// </div>
    ///
    /// # Example
    /// ```
    ///  use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    ///
    /// assert!(reader.can_read_n::<2>());
    /// # }
    /// ```
    ///
    pub fn can_read_n<const N: usize>(&self) -> bool {
        self.contents.peek_n::<N>().is_some()
    }

    /// Determines if the character before indice `ind` was a space.
    /// This doesn't use the iterator but the last spacing information seperately tracked.
    ///
    /// Please note that this function **only works with the latest read space**, this behavior is currently intended but will change if needed.
    /// This limitation allows us to store less information.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new(" e".char_indices());
    ///
    /// assert_eq!(reader.read_opt(), Some(' '));
    ///
    /// let e_position = reader.position();
    /// assert_eq!(reader.read_opt(), Some('e'));
    ///
    /// assert!(reader.has_previously_space(e_position));
    /// # }
    /// ```
    ///
    #[inline]
    pub const fn has_previously_space(&self, ind: usize) -> bool {
        ind != 0 && self.last_spacing_pos == ind - 1
    }

    /// Reads the currently **tracked** position of the reader.
    ///
    /// Said position is an indice of the current char, this position does not represent the
    /// actual position within the string but within the reader. The first element of a newly created
    /// char reader will have position indice `0` regardless of where it is in the original string.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new(" e".char_indices());
    ///
    /// assert_eq!(reader.position(), 0);
    /// assert_eq!(reader.read_opt(), Some(' '));
    /// assert_eq!(reader.position(), 1);
    /// # }
    /// ```
    ///
    #[inline]
    #[deprecated]
    pub const fn position(&self) -> usize {
        self.tracked_pos
    }

    /// Modifies the currently **tracked** position of the reader.
    /// This position is not the actual iterator position but only the tracked one.
    ///
    /// Said position is an indice of the current char, this position does not represent the
    /// actual position within the string but within the reader. The first element of a newly created
    /// char reader will have position indice `0` regardless of where it is in the original string.
    ///
    /// This function is unsafe because it will break stuff like diagnostics and anything that relies on knowing the position of a character inside of a file.
    /// This should thus be used cautiously.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new(" e".char_indices());
    ///
    /// assert_eq!(reader.position(), 0);
    /// unsafe { reader.set_position(1); }
    /// assert_eq!(reader.position(), 1);
    /// # }
    /// ```
    ///
    #[deprecated]
    pub const unsafe fn set_position(&mut self, pos: usize) {
        self.tracked_pos = pos;
    }

    /// Obtains the current position (within the lexer) of iterator.
    /// This is equivalent to the byte offset count from the start of the content string.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::{LexerPos, char::LexerCharReader};
    ///
    /// let mut reader: LexerCharReader = LexerCharReader::new(" e".char_indices());
    /// let pos: LexerPos = reader.pos();
    /// ```
    ///
    #[inline(always)]
    pub fn pos(&self) -> LexerPos {
        let ind = self.contents.inner.offset();

        LexerPos { ind: ind as u32 }
    }

    /// Potentially reads the next character contained within the iterator and updates tracked data.
    ///
    /// This function also handles *special characters* (like spaces) to update spacing data.
    ///
    /// # Returns
    /// This function returns [`None`] if no more characters were able to be read. If it was able to be read, it returns the [`char`] after updating tracked data.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("a".char_indices());
    /// assert_eq!(reader.read_opt(), Some('a'));
    /// # }
    /// ```
    ///
    pub fn read_opt(&mut self) -> Option<char> {
        let (_, val) = self.contents.inner.next()?;
        self.handle_special_char(val);
        self.tracked_pos += 1;

        Some(val)
    }

    /// Assumes there is a character left to read within the iterator.
    /// A safe version of this function would be [`Self::read_opt`] since this function is unsafe.
    ///
    /// <div class="warning">
    /// This function uses unsafe code to skip checks. Make sure there is at least one character left in the iterator, else this function results in UB.
    /// </div>
    ///
    /// This function also updates tracked data and handles *special characters* just like [`Self::read_opt`].
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("a".char_indices());
    /// unsafe { assert_eq!(reader.read(), 'a') };
    /// # }
    /// ```
    ///
    #[inline]
    pub fn read(&mut self) -> char {
        unsafe { self.read_opt().unwrap_unchecked() }
    }

    /// Skips the next character *if there is one*.
    /// If there isn't any next character to read, this function does nothing.
    ///
    /// This function updates the tracked position but it **doesn't update** the other tracked information (such as *spacing info*).
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("ab".char_indices());
    ///
    /// reader.skip();
    /// assert_eq!(reader.read_opt(), Some('b'));
    /// # }
    /// ```
    ///
    pub fn skip(&mut self) {
        if self.contents.inner.next().is_some() {
            self.tracked_pos += 1;
        }
    }

    /// A version of [`skip`](Self::skip) that skips a given amount (`N`) of characters.
    /// If there isn't any character to read, this function does nothing.
    ///
    /// This function updates the tracked position based on the *actual amount skipped* not the total given one (that may include non-existing elements because `left_in_iter < N`).
    /// It **doesn't update** the other trcked information (such as *spacing info*) like [`skip`](Self::skip).
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    ///
    /// reader.skip_n::<2>();
    /// assert_eq!(reader.read_opt(), Some('c'));
    /// # }
    /// ```
    ///
    pub fn skip_n<const N: usize>(&mut self) {
        for i in 0..N {
            if self.contents.inner.next().is_none() {
                self.tracked_pos += i + 1;
                return;
            }
        }

        self.tracked_pos += N;
    }

    /// Reads the next token if there is one without incrementing the iterator, conditionally returning the char as an [`Option<char>`].
    ///
    /// This doesn't update the tracked data or any data (since it is peeking and not reading).
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek.
    /// </div>
    ///
    /// # Returns
    /// - [`None`]: There are no characters left to read (within the char iterator).
    /// - [`Some`]: The next character was successfully read.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    ///
    /// assert_eq!(reader.peek_opt(), Some('a'));
    /// assert_eq!(reader.peek_opt(), Some('a')); // iterator hasn't moved.
    /// # }
    /// ```
    ///
    pub fn peek_opt(&self) -> Option<char> {
        self.contents.peek()
    }

    /// Assumes there is a next character to read. This reads the character without incrementing the iterator.
    /// A safe version of this function would be [`peek_opt`](Self::peek_opt) since this function is unsafe.
    ///
    /// This doesn't update the tracked data or any data (since it is peeking and not reading).
    ///
    /// <div class="warning">
    /// This function uses unsafe code to skip checks. Make sure there is at least one character left in the iterator, else this function results in UB.
    /// </div>
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    ///
    /// assert_eq!(reader.peek(), 'a');
    /// assert_eq!(reader.peek(), 'a'); // iterator hasn't moved.
    /// # }
    /// ```
    ///
    #[inline]
    pub fn peek(&self) -> char {
        unsafe { self.peek_opt().unwrap_unchecked() }
    }

    /// A variant of [`peek_opt`](Self::peek_opt) that reads the `N`-th character after the current point, conditionally returning the char as a [`Option<char>`].
    ///
    /// This doesn't update the tracked data or any data (since it is peeking and not reading).
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek.
    /// </div>
    ///
    /// # Returns
    /// - [`None`]: There were less than `N` characters left to read (within the char iterator).
    /// - [`Some`]: The character was successfully read.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    ///
    /// assert_eq!(reader.peek_n::<2>(), Some('c'));
    /// # }
    /// ```
    ///
    pub fn peek_n<const N: usize>(&self) -> Option<char> {
        let mut iter_copy = self.clone();
        iter_copy.skip_n::<N>();

        iter_copy.peek_opt()
    }

    /// Creates a [`Token`] based on the given token kind and the contained metadata.
    /// This function is mainly used to inherit the reader current metadata (such as spacing) to the token.
    ///
    /// Furthermore, the token kind has to live within lifetime `'contents` as well.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::{char::LexerCharReader, LexerPos};
    /// use calsc_lexer::tokens::TokenKind;
    ///
    /// # fn main() {
    /// let mut reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    /// let pos: LexerPos = reader.pos();
    ///
    /// let kind = TokenKind::EOF;
    ///
    /// let tok = reader.create_tok(kind, pos, pos);
    /// # }
    /// ```
    ///
    pub fn create_tok(
        &self,
        kind: TokenKind<'contents>,
        start: LexerPos,
        end: LexerPos,
    ) -> Token<'contents> {
        let span = Span::from_start_end(start.ind, end.ind).unwrap(); // TODO: add a compiler bug diagnostic here!

        Token::new(kind, span, self.has_previously_space(start.ind as usize))
    }

    /// Consumes the reader and hands out the character iterator.
    ///
    /// # Example
    /// ```
    /// use calsc_lexer::iterator::char::LexerCharReader;
    /// use calsc_utils::str::PeekableChars;
    ///
    /// # fn main() {
    /// let reader: LexerCharReader<'_> = LexerCharReader::new("abc".char_indices());
    /// let char_iterator: PeekableChars<'_> = reader.inner_iter();
    /// # }
    /// ```
    ///
    pub fn inner_iter(self) -> PeekableChars<'contents> {
        self.contents
    }
}

impl<'a> LexerCharReader<'a> {
    /// Handles special characters (such as space characters) in order to udpate additional metadata.
    /// This handling is skipped by the peeking functions and the skip functions.
    ///
    /// You generally should not use this function by yourself (outside of self implementations.)
    ///
    const fn handle_special_char(&mut self, val: char) {
        if matches!(val, ' ' | '\n' | '\t') {
            self.last_spacing_pos = self.tracked_pos;
        }
    }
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
