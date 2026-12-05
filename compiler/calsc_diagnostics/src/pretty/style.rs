use crate::code::Category;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BufferedStyle {
    MainHeaderMsg,
    HeaderMsg,
    LineAndCol,
    LineNum,
    Quotation,
    UnderlinePrimary,
    UnderlineSecondary,
    LabelPrimary,
    LabelSecondary,
    NoStyle,
    Level(Category),
}

impl BufferedStyle {
    #[inline(always)]
    pub const fn is_naturally_overwritable(&self) -> bool {
        matches!(self, Self::NoStyle | Self::Quotation)
    }
}
