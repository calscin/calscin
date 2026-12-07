use crate::{
    Category, DiagnosticCode,
    pretty::parts::{Text, Title},
};

pub(crate) trait TitleLike {
    fn category(&self) -> &Category;
    fn code(&self) -> Option<&DiagnosticCode>;
    fn text(&self) -> &str;
    fn is_primary(&self) -> bool;
    fn allows_styling(&self) -> bool;
}

#[derive(Debug, Clone)]
pub enum TitleOrText<'a> {
    Title(&'a Title<'a>),
    Text(&'a Text<'a>),
}

impl TitleLike for Title<'_> {
    fn category(&self) -> &Category {
        &self.code.category
    }

    fn is_primary(&self) -> bool {
        self.is_primary
    }

    fn allows_styling(&self) -> bool {
        !self.is_primary
    }

    fn code(&self) -> Option<&DiagnosticCode> {
        Some(&self.code)
    }

    fn text(&self) -> &str {
        self.text
    }
}

impl TitleLike for Text<'_> {
    fn category(&self) -> &Category {
        &self.category
    }

    fn code(&self) -> Option<&DiagnosticCode> {
        None
    }

    fn is_primary(&self) -> bool {
        false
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
    fn is_primary(&self) -> bool {
        match self {
            Self::Text(text) => text.is_primary(),
            Self::Title(title) => title.is_primary(),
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
