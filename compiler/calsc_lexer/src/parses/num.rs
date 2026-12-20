//!
//! Parsers related to number and numerals.
//!

use calsc_diagnostics::Diagnosed;
use calsc_utils::maths::gcd;

use crate::{
    iterator::char::LexerCharReader,
    tokens::{
        Token, TokenKind,
        lits::{FloatingLiteral, IntLiteral, Literal, NumberLiteralFormat},
    },
};

/// Parses a number literal within the lexer.
///
/// # Sign parsing
/// Number literals can have optionally a sign (`-`) to specify it is negative. This
/// sign is **always** at the start of the literal.
///
/// Furthermore, the `+` sign cannot be placed at the start of a number literal.
/// Allowing this would be redundant since number literals are naturally positive.
///
/// # Floating part
/// Number literals can also have a *floating part* (`.<digits>`). A literal can only have one floating part and it should be at the **end** of the
/// literal.
///
/// The floating part parsing is compatible with a `-` sign or not and every number parsing format.
///
/// A number literal doesn't have to necessarily have an integer part to have a floating part. For example `.5` is equal to `0.5`.
///
/// # Number format
///
/// Number literals can be written in multiple formats to allow cleaner reading within certain situations. The lexer allows for the following formats:
/// - Decimal
/// - Hexadecimal
/// - Binary
///
/// Any number format is available for any number literal (regardless of sign presence or floating part presence).
/// **NOTE:** If a floating part is present, the floating part must be in the same format as the integer part.
///
/// Furthermore, using a number format different from *Decimal* implies using a prefix to indicate which format the lexer should parse with.
/// This prefix should be put **after** the sign if there is one. Here are the prefixes depending on the format:
///  | Format      | Prefix |
///  |-------------|--------|
///  | Decimal     | None   |
///  | Hexadecimal | `0x`   |
///  | Binary      | `0b`   |
///
pub fn parse_number<'contents>(
    reader: &mut LexerCharReader<'contents>,
) -> Diagnosed<Token<'contents>> {
    let start_char_ind = reader.pos();

    let mut within_floating_part = false;

    let has_minus_sign = reader.peek() == '-';

    if has_minus_sign {
        reader.skip();
    }

    let format: NumberLiteralFormat = match (reader.peek(), reader.peek_n::<1>()) {
        ('0', Some('x')) => {
            reader.skip_n::<2>(); // Skips '0x'
            NumberLiteralFormat::Hexadecimal
        }
        ('0', Some('b')) => {
            reader.skip_n::<2>(); // Skips '0b'
            NumberLiteralFormat::Binary
        }
        _ => NumberLiteralFormat::Decimal,
    };

    let format_radix = format.get_radix();

    let mut number_part: u128 = 0;
    let mut mantissa_split: u32 = 0;

    while reader.can_read() {
        let char = reader.peek();
        match char {
            c if c == '.' && !within_floating_part => {
                within_floating_part = true;
                reader.skip();
            }

            c if matches!(c, '0'..='9' | 'A'..='Z' | 'a' ..='z')
                && char.to_digit(format_radix).is_some() =>
            {
                if within_floating_part {
                    mantissa_split += 1; // Increment the mantissa "amount of digits" by one. This is to generate fractions of floats.
                }

                let num_digit = char.to_digit(format_radix).unwrap(); // We know from the match condition that this is a valid digit.

                let part = number_part.wrapping_mul(format_radix as u128);
                number_part = part.wrapping_add(num_digit as u128);
                reader.skip();
            }

            _ => break,
        }
    }

    let literal = if within_floating_part {
        let frac_denominator = format_radix.pow(mantissa_split) as u128;

        let divisor = gcd(frac_denominator, number_part);

        Literal::Floating(FloatingLiteral {
            numerator: number_part / divisor,
            denominator: frac_denominator / divisor,
            positive: !has_minus_sign,
            parsed_format: format,
        })
    } else {
        Literal::Integer(IntLiteral {
            value: number_part,
            positive: !has_minus_sign,
            parsed_format: format,
        })
    };

    let end = reader.pos();

    Ok(reader.create_tok(TokenKind::Literal(literal), start_char_ind, end))
}
