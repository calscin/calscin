/// Represents a literal within the lexer. A literal is a "raw value" (like a number or more!)
/// The [`Literal`] enum stores said value and some value related metadata (no token related metadata.)
pub enum Literal<'file_content> {
    Integer(u128),
    Floating(f64),

    Boolean(bool),

    Char(char),
    String(&'file_content str),
}
