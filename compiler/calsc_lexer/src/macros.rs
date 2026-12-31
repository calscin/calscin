//!
//! Internal macros used to generate types such as enums for token types and more.
//!

macro_rules! token_kinds_ty {
    ($($entry:ident $(<$repr:literal>)? $([$parsing:literal])? $(=> [$val:ty] ($varname: ident))?),* $(,)?) => {
        /// The "kind" / type of a lexer token.
        /// Most token kinds are precise and represent a *single* token possibility. The token kind [`TokenKind::EOF`] is used
        /// to represent the end of the file and is created whenever the lexer encounters the file's `EOF` character.
        ///
        /// The `'file` lifetime represents the scope of the file's contents, this lifetime is mostly used for data
        /// within broad token kinds.
        ///
        /// The [`TokenKind`] enum is usually generated using a macro.
        ///
        /// # Broad token kinds
        /// There also exists some broader token kinds that allow to represent "unknown" data such as *user-defined identifiers* like variable names.
        /// Furthermore, broader token kinds are used to represent literals.
        ///
        /// Said broad token kinds contain additional data from the kind, these include things like the literal's value or the string's text.
        ///
        /// There currently are **three** broad token kinds: [`TokenKind::Ident`], [`TokenKind::Literal`] and [`TokenKind::Comment`].
        ///
        /// # Handling of parsing
        /// Most non-broad tokens are automatically parsed and handled through a macro, however broad token kinds require a *parser* in order to generate them.
        ///
        #[derive(PartialEq, Debug)]
        pub enum TokenKind<'file> {
            $(
                #[doc = token_kinds_ty!(@doc repr $entry $(<$repr>)? )]
                #[doc = token_kinds_ty!(@doc parse $entry $([$parsing])? )]
                $entry $(($val))?
            ),*
        }

        impl<'file> std::fmt::Display for TokenKind<'file> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(
                        Self::$entry $(($varname))? => token_kinds_ty!(@display $entry f $(<$repr>)? $(=> [$val] ($varname))?)
                        ),*
                }
            }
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

        pub(crate) use parse_token_kind;
    };

    (@display $entry:ident $fmt:ident <$repr: literal>) => {
        $fmt.write_str($repr)
    };

    (@display $entry:ident $fmt:ident => [$val:ty] ($varname: ident)) => {
        $varname.fmt($fmt)
    };

    (@display $entry:ident $fmt:ident) => {
        compile_error!(concat!("Entry ", stringify!($entry), " does not have any Display fmt!"))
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
    ($($entry: ident $(<$repr:literal>)? $([$parsing:literal])? $(=> [$val:ty] ($varname: ident))?),* $(,)? + $def: ident) => {
        /// The data of a *identifier* token within the lexer.
        ///
        /// Common identifiers, such as language-defined ones (also named *keywords*) get their own Identifier kind.
        ///
        /// In order to represent user-defined identifiers, the [`Ident::Generic`] identifier kind is used,
        /// it stores the "text" value of the identifier as a raw string.
        ///
        #[derive(Debug, PartialEq)]
        pub enum Ident<'file> {
            $(
                #[doc = ident_kinds_ty!(@doc repr $entry $(<$repr>)? )]
                #[doc = ident_kinds_ty!(@doc parse $entry $([$parsing])? )]
                $entry $(($val))?
            ),*
        }

        impl<'file> std::fmt::Display for Ident<'file> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(
                        Self::$entry $(($varname))? => ident_kinds_ty!(@display $entry f $(<$repr>)? $(=> [$val] ($varname))?)
                   ),*
                }
            }
        }

        macro_rules! parse_ident_kind {
            ($v: tt) => {
                match $v {
                    $(
                        $($parsing => crate::tokens::idents::Ident::$entry,)?
                    )*
                    _ => crate::tokens::idents::Ident::Generic($v)
                }
            }
        }

        pub(crate) use parse_ident_kind;
    };

    (@display $entry:ident $fmt: ident <$repr: literal>) => {
        $fmt.write_str($repr)
    };

    (@display $entry:ident $fmt: ident => [$val:ty] ($varname: ident)) => {
        $varname.fmt($fmt)
    };

    (@display $entry:ident $fmt: ident) => {
        compile_error!(concat!("Entry "), stringify!($entry), " does not have any Display fmt!")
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
