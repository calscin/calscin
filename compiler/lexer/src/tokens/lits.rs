/// Represents a literal within the lexer. A literal is a "raw value" (like a number or more!)
/// The [`Literal`] enum stores said value and some value related metadata (no token related metadata.)
///
/// The lifetime `file_content` represents the lifetime of the initially read string from the file.
/// This avoids copying the literal's content (for strings).
#[derive(Debug, PartialEq)]
pub enum Literal<'file_content> {
    /// The integer literal.
    /// Represents values such as `1234`.
    Integer {
        /// The actual value of the literal
        value: u128,

        /// The positivity of the value.
        positive: bool,

        /// The format the literal was parsed with.
        parsed_format: NumberLiteralFormat,
    },

    /// The floating / float literal.
    /// Represents values such as `12.34`.
    Floating {
        /// The numerator part of the fraction
        numerator: u128,

        /// The denominator part of the fraction
        denominator: u128,

        /// The positivity of the value.
        positive: bool,

        /// The format the literal was parsed with.
        parsed_format: NumberLiteralFormat,
    },

    /// The boolean literal.
    /// Represents the values like `true` and `false`.
    Boolean(bool),

    /// The character (`char`) literal.
    /// Represents text characters (such as `e`).
    Char(char),

    /// The string literal.
    /// Represents entire texts (multiple characters) literals such as (`"hello world"`).
    String(&'file_content str),
}

///
/// The parsing format of the number literals (usually integers).
/// This is mostly used for parsing purposes and more.
///
#[derive(Debug, PartialEq)]
pub enum NumberLiteralFormat {
    Decimal,
    Hexadecimal,
    Binary,
}

impl NumberLiteralFormat {
    #[inline]
    pub const fn get_radix(&self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Decimal => 10,
            Self::Hexadecimal => 16,
        }
    }
}
