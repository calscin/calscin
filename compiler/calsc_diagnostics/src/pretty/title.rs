//!
//! Utilities for using [`Title`] seamlessly with [`Text`] on some functions.
//!

use crate::{
    Category, DiagnosticCode,
    pretty::parts::{Text, Title},
};

/// Trait that both [`Title`] and [`Text`] implement to allow for functions
/// to access common properties.
///
/// A non `dyn` way of accessing such properties is with [`TitleOrText`].
///
pub(crate) trait TitleLike {
    fn category(&self) -> &Category;
    fn code(&self) -> Option<&DiagnosticCode>;
    fn text(&self) -> &str;
    fn allows_styling(&self) -> bool;
}

/// Allows for non-monomorphization non-dyn usage of [`TitleLike`].
#[derive(Debug, Clone)]
pub enum TitleOrText<'a> {
    /// The inner is a title.
    Title(&'a Title<'a>),

    /// The inner is a text.
    Text(&'a Text<'a>),
}

impl TitleLike for Title<'_> {
    fn category(&self) -> &Category {
        &self.code.category
    }

    fn allows_styling(&self) -> bool {
        !self.is_primary
    }

    fn code(&self) -> Option<&DiagnosticCode> {
        Some(&self.code)
    }

    fn text(&self) -> &str {
        &self.text
    }
}

impl TitleLike for Text<'_> {
    fn category(&self) -> &Category {
        &self.category
    }

    fn code(&self) -> Option<&DiagnosticCode> {
        None
    }

    fn allows_styling(&self) -> bool {
        true
    }

    fn text(&self) -> &str {
        self.text
    }
}

impl TitleLike for TitleOrText<'_> {
    #[inline]
    fn category(&self) -> &Category {
        match self {
            Self::Text(text) => text.category(),
            Self::Title(title) => title.category(),
        }
    }

    #[inline]
    fn code(&self) -> Option<&DiagnosticCode> {
        match self {
            Self::Text(text) => text.code(),
            Self::Title(title) => title.code(),
        }
    }

    #[inline]
    fn allows_styling(&self) -> bool {
        match self {
            Self::Text(text) => text.allows_styling(),
            Self::Title(title) => title.allows_styling(),
        }
    }

    #[inline]
    fn text(&self) -> &str {
        match self {
            Self::Text(text) => text.text(),
            Self::Title(title) => title.text(),
        }
    }
}
