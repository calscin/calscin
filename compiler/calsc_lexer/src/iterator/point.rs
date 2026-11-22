use calsc_errs::BytePos;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexerPoint {
    char_ind: u32,
    byte_ind: u32,
}

impl LexerPoint {
    pub(crate) const fn new(char_ind: u32, byte_ind: u32) -> Self {
        Self { char_ind, byte_ind }
    }

    pub const fn char(&self) -> u32 {
        self.char_ind
    }

    pub const fn byte(&self) -> u32 {
        self.byte_ind
    }
}

impl Into<BytePos> for LexerPoint {
    #[inline]
    fn into(self) -> BytePos {
        BytePos(self.byte_ind)
    }
}

impl PartialOrd for LexerPoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.byte_ind.partial_cmp(&other.byte_ind)
    }
}

impl Ord for LexerPoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.byte_ind.cmp(&other.byte_ind)
    }
}
