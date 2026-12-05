use crate::pretty::style::BufferedStyle;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BufferedChar {
    char: char,
    style: BufferedStyle,
}

impl BufferedChar {
    pub(crate) const SPACE: BufferedChar = BufferedChar::new(' ', BufferedStyle::NoStyle);

    pub const fn new(char: char, style: BufferedStyle) -> BufferedChar {
        Self { char, style }
    }
}
