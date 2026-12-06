use crate::{
    Category, DiagnosticCode,
    pretty::parts::{Text, Title},
};

pub(crate) trait TitleLike {
    fn code_category(&self) -> &Category;
    fn code(&self) -> Option<&DiagnosticCode>;
    fn text(&self) -> &str;
    fn is_primary(&self) -> bool;
    fn allows_styling(&self) -> bool;
}

impl TitleLike for Title<'_> {
    fn code_category(&self) -> &Category {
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
