//!
//! Definitions related to identifier tokens within the lexer.
//!

use crate::macros::ident_kinds_ty;

ident_kinds_ty!(
    Generic => [&'file str => val],

    Fn <"fn"> ["fn"],
    Return <"ret"> ["ret"],

    Pub <"pub"> ["pub"],
    Priv <"priv"> ["priv"],

    If <"if"> ["if"],
    Else <"else"> ["else"],

    For <"for"> ["for"],
    While <"while"> ["while"],
    Loop <"loop"> ["loop"],
    Break <"break"> ["break"],

    Let <"let"> ["let"],
    Mut <"mut"> ["mut"],

    +Generic
);

pub(crate) use parse_ident_kind;
