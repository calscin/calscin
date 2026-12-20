use calsc_lexer::{
    iterator::LexerTokenIterator,
    tokens::{
        TokenKind,
        lits::{
            IntLiteral,
            Literal::{self},
            NumberLiteralFormat,
        },
    },
};
use calsc_span::SourceMapFileIdx;

#[test]
fn parse_int() {
    let mut lexer = LexerTokenIterator::new(
        "123456789 0x75BCD15 0b111010110111100110100010101".char_indices(),
        unsafe { SourceMapFileIdx::from(0) },
    );

    let a = lexer.next().unwrap();
    let b = lexer.next().unwrap();
    let c = lexer.next().unwrap();

    assert_eq!(
        a.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: true,
            parsed_format: NumberLiteralFormat::Decimal
        }))
    );

    assert_eq!(
        b.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: true,
            parsed_format: NumberLiteralFormat::Hexadecimal
        }))
    );

    assert_eq!(
        c.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: true,
            parsed_format: NumberLiteralFormat::Binary
        }))
    );
}

#[test]
fn parse_int_neg() {
    let mut lexer = LexerTokenIterator::new(
        "-123456789 -0x75BCD15 -0b111010110111100110100010101".char_indices(),
        unsafe { SourceMapFileIdx::from(0) },
    );

    let a = lexer.next().unwrap();
    let b = lexer.next().unwrap();
    let c = lexer.next().unwrap();

    assert_eq!(
        a.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: false,
            parsed_format: NumberLiteralFormat::Decimal
        }))
    );

    assert_eq!(
        b.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: false,
            parsed_format: NumberLiteralFormat::Hexadecimal
        }))
    );

    assert_eq!(
        c.kind,
        TokenKind::Literal(Literal::Integer(IntLiteral {
            value: 123456789,
            positive: false,
            parsed_format: NumberLiteralFormat::Binary
        }))
    );
}
