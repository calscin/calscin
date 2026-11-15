//!
//! Definitions related to literal tokens within the lexer.
//!

use utils::str::PeekableSizedChars;

/// Represents a literal within the lexer. A literal is a "raw value" (like a number or more!)
/// The [`Literal`] enum stores said value and some value related metadata (no token related metadata.)
///
/// The lifetime `file_content` represents the lifetime of the initially read string from the file.
/// This avoids copying the literal's content (for strings).
#[derive(Debug)]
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
    String(PeekableSizedChars<'file_content>),
}

///
/// The parsing format of the number literals (usually integers).
/// This is mostly used for parsing purposes and more.
///
#[derive(Debug, PartialEq)]
pub enum NumberLiteralFormat {
    /// The decimal number format.
    /// Uses a radix of `10`.
    ///
    /// # Examples
    /// - `12345`
    /// - `123.45`
    Decimal,

    /// The hexadecimal number format.
    /// Uses a radix of `16`.
    ///
    /// # Examples
    /// - `0x3039`
    /// - `0x7B.2D`
    Hexadecimal,

    /// The binary number format.
    /// Uses a radix of `2`.
    ///
    /// # Examples
    /// - `0b0011000000111001`
    /// - `0b01111011.00101101`
    ///
    Binary,
}

impl NumberLiteralFormat {
    /// Gets the radix corresponding to the given number format.
    ///
    /// # Example
    /// ```
    /// assert_eq!(NumberLiteralFormat::Decimal.get_radix(), 10);
    /// assert_eq!(NumberLiteralFormat::Hexadecimal.get_radix(), 16);
    /// assert_eq!(NumberLiteralFormat::Binary.get_radix(), 2);
    /// ```
    ///
    #[inline]
    pub const fn get_radix(&self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Decimal => 10,
            Self::Hexadecimal => 16,
        }
    }
}

impl<'str> PartialEq for Literal<'str> {
    fn eq(&self, _: &Self) -> bool {
        panic!("Equality amoungst literals is not supported.")
    }
}
