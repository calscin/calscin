//!
//! Definitions related to literal tokens within the lexer.
//!

use std::fmt::{Display, Formatter, Result as FmtResult, Write};

use calsc_utils::str::PeekableSizedChars;

/// Represents a literal within the lexer. A literal is a "raw value" (like a number or more!)
/// The [`Literal`] enum stores said value and some value related metadata (no token related metadata.)
///
/// The lifetime `file_content` represents the lifetime of the initially read string from the file.
/// This avoids copying the literal's content (for strings).
#[derive(Debug)]
pub enum Literal<'file_content> {
    /// The integer literal.
    /// Represents values such as `1234`.
    Integer(IntLiteral),

    /// The floating / float literal.
    /// Represents values such as `12.34`.
    Floating(FloatingLiteral),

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

#[derive(Debug, PartialEq)]
pub struct IntLiteral {
    /// The actual value of the literal
    pub value: u128,

    /// The positivity of the value.
    pub positive: bool,

    /// The format the literal was parsed with.
    pub parsed_format: NumberLiteralFormat,
}

#[derive(Debug, PartialEq)]
pub struct FloatingLiteral {
    /// The numerator part of the fraction
    pub numerator: u128,

    /// The denominator part of the fraction
    pub denominator: u128,

    /// The positivity of the value.
    pub positive: bool,

    /// The format the literal was parsed with.
    pub parsed_format: NumberLiteralFormat,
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
    /// use calsc_lexer::tokens::lits::NumberLiteralFormat;
    ///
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

impl<'file> PartialEq for Literal<'file> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Boolean(a), Self::Boolean(b)) => a == b,
            (Self::Char(a), Self::Char(b)) => a == b,
            (Self::Integer(a), Self::Integer(b)) => a == b,
            (Self::Floating(a), Self::Floating(b)) => a == b,
            (Self::String(a), Self::String(b)) => {
                if a.elems_left != b.elems_left {
                    return false;
                }

                let mut cloned_a = a.clone();
                let mut cloned_b = b.clone();

                for _ in 0..a.elems_left {
                    if cloned_a.next() != cloned_b.next() {
                        return false;
                    }
                }

                true
            }
            _ => false,
        }
    }
}

/// Simple displaying of int literal.
/// This doesn't take the format into account!
impl Display for IntLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if !self.positive {
            f.write_char('-')?;
        }

        self.value.fmt(f)
    }
}

/// Approximate float representation display of frac
impl Display for FloatingLiteral {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if !self.positive {
            f.write_char('-')?;
        }

        let mask = (1 << 64) - 1;

        // We first check if we *could* write such number within a f64 (Rust's largest float)
        // If we can't, we represent it as fractionary form.
        if (self.denominator & !mask | self.numerator & !mask) != 0 {
            self.numerator.fmt(f)?;
            f.write_char('/')?;
            self.denominator.fmt(f)
        } else {
            let approx_deno = self.denominator as f64;
            let approx_numerator = self.numerator as f64;

            let approx_f = approx_numerator / approx_deno;

            approx_f.fmt(f)
        }
    }
}

impl<'file> Display for Literal<'file> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Integer(int_val) => write!(f, "{int_val} (int literal)"),
            Self::Floating(float_val) => write!(f, "{float_val} (float literal)"),
            Self::Boolean(bool_val) => write!(f, "{bool_val} (boolean literal)"),
            Self::Char(char_val) => write!(f, "`\'{char_val}\'` (char literal)"),
            Self::String(str_val) => write!(f, "`\"{str_val}\"` (string literal)"),
        }
    }
}
