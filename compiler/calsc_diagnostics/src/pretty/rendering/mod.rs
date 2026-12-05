use crate::pretty::{
    PrettyEmitter, num_decimal_digits, parts::PrettiedDiagnostic, preproc::Preprocessed,
};

pub(crate) const ANONYMIZED_LINE_NUM: &'static str = "LL";

pub struct RenderingConfig {
    pub(crate) anon_origin_line_nums: bool,
    pub(crate) anon_snippet_line_nums: bool,
    pub(crate) term_width: usize,
    pub(crate) decor_style: Decoration,
}

pub enum Decoration {
    Ascii,
    Unicode,
}

impl<'a> PrettyEmitter<'a> {
    pub fn render(
        &'a self,
        prettied: &'a PrettiedDiagnostic<'a>,
        conf: &RenderingConfig,
    ) -> String {
        let Preprocessed {
            max_line_num,
            prettied,
        } = Preprocessed::preprocess(prettied, self);

        let max_line_num_len = if conf.anon_snippet_line_nums {
            ANONYMIZED_LINE_NUM.len()
        } else {
            num_decimal_digits(max_line_num)
        };

        let mut out_string = String::new();

        // TODO: add rendering

        out_string
    }
}
