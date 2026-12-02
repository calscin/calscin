#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Level {
    Bug,
    Error,
    Warning,
    Info,
}

impl Level {
    #[inline]
    pub const fn should_abort(&self) -> bool {
        matches!(self, Self::Bug)
    }

    #[inline]
    pub const fn pretty_name(&self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }

    #[inline]
    pub const fn code_prefix(&self) -> char {
        match self {
            Self::Bug => 'B',
            Self::Error => 'E',
            Self::Warning => 'W',
            Self::Info => 'I',
        }
    }
}
