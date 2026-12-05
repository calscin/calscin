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
