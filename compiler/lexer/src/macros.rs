//!
//! Internal macros used to generate types such as enums for token types and more.
//!

macro_rules! token_kinds_ty {
    ($($entry:ident $(<$repr:literal>)? $([$parsing:literal])? $(=> [$val:ty])?),* $(,)?) => {
        #[derive(PartialEq, Debug)]
        pub enum TokenKind<'file> {
            $(
                #[doc = token_kinds_ty!(@doc repr $entry $(<$repr>)? )]
                #[doc = token_kinds_ty!(@doc parse $entry $([$parsing])? )]
                $entry $(($val))?
            ),*
        }

        macro_rules! parse_token_kind {
            ($raw_val: tt) => {
                match $raw_val {
                    $(
                        $($parsing => Some(crate::tokens::TokenKind::$entry),)?
                    )*
                    _ => None
                }
            };
        }
    };

    (@doc repr $entry:ident <$repr: literal>) => {
        concat!("Display: `", $repr, "`")
    };

    (@doc parse $entry:ident [$parsing:literal]) => {
        concat!("Parsed: `", $parsing, "`")
    };

    (@doc repr $entry:ident) => {
        "Display: None"
    };

    (@doc parse $entry:ident) => {
        "Parse: None"
    };
}

macro_rules! ident_kinds_ty {
    ($($entry: ident $(<$repr:literal>)? $([$parsing:literal])? $(=> [$val:ty])?),* $(,)? + $def: ident) => {
        #[derive(Debug, PartialEq)]
        pub enum Ident<'file> {
            $(
                #[doc = ident_kinds_ty!(@doc repr $entry $(<$repr>)? )]
                #[doc = ident_kinds_ty!(@doc parse $entry $([$parsing])? )]
                $entry $(($val))?
            ),*
        }
    };

    (@doc repr $entry:ident <$repr: literal>) => {
        concat!("Display: `", $repr, "`")
    };

    (@doc parse $entry:ident [$parsing:literal]) => {
        concat!("Parsed: `", $parsing, "`")
    };

    (@doc repr $entry:ident) => {
        "Display: None"
    };

    (@doc parse $entry:ident) => {
        "Parse: None"
    };
}

pub(crate) use ident_kinds_ty;
pub(crate) use token_kinds_ty;
