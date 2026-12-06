use crate::{
    Category,
    pretty::{
        PrettyEmitter,
        buff::PrettyBuffer,
        num_decimal_digits,
        parts::{PrettiedDiagnostic, Title, TitleStyle},
        preproc::Preprocessed,
        str_width,
        style::BufferedStyle,
        title::{TitleLike, TitleOrText},
    },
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

        let mut buffer = PrettyBuffer::new();
        let main_category = prettied.diag.primary_cat.clone();

        out_string
    }

    pub(crate) fn render_title(
        &'a self,
        conf: &RenderingConfig,
        title: &'a TitleOrText<'a>,
        max_line_num_len: usize,
        buffer: &mut PrettyBuffer,
        style: TitleStyle,
        is_cont: bool,
        buffer_msg_line_offset: usize,
    ) {
        let (label_style, title_elem_style) = match style {
            TitleStyle::Primary => (
                BufferedStyle::Level(title.category().clone()),
                BufferedStyle::MainHeaderMsg,
            ),
            TitleStyle::Secondary => (
                BufferedStyle::Level(title.category().clone()),
                BufferedStyle::HeaderMsg,
            ),
            TitleStyle::Message => {
                for _ in 0..max_line_num_len {
                    buffer.append(buffer_msg_line_offset, " ", BufferedStyle::NoStyle);
                }

                self.draw_note_sep(
                    conf,
                    buffer,
                    buffer_msg_line_offset,
                    max_line_num_len + 1,
                    is_cont,
                );
                (BufferedStyle::MainHeaderMsg, BufferedStyle::NoStyle)
            }
        };

        let mut label_width = 0;

        if title.category() != &Category::Hide {
            let category = title.category().clone();

            buffer.append(
                buffer_msg_line_offset,
                category.pretty_name(),
                label_style.clone(),
            );
            label_width += str_width(category.pretty_name());

            if let Some(diag_code) = title.code()
                && let Some(code) = diag_code.code
            {
                let code_str = &format!("[{}{}]", title.category().pretty_prefix(), code);

                buffer.append(buffer_msg_line_offset, code_str, label_style);
                label_width += str_width(code_str);
            }

            buffer.append(buffer_msg_line_offset, ": ", title_elem_style.clone());
            label_width += 2;
        }

        let padding = " ".repeat(if style == TitleStyle::Message {
            max_line_num_len + 3 + label_width
        } else {
            label_width
        });

        let (title_str, sty) = if title.allows_styling() {
            (title.text(), BufferedStyle::NoStyle)
        } else {
            (title.text(), title_elem_style) // If this causes issues, normalize the spaces
        };

        for (i, text) in title_str.split('\n').enumerate() {
            if i != 0 {
                buffer.append(buffer_msg_line_offset + i, &padding, BufferedStyle::NoStyle);

                if style == TitleStyle::Message
                    && is_cont
                    && matches!(conf.decor_style, Decoration::Unicode)
                {
                    self.draw_col_sep_no_space(
                        conf,
                        buffer,
                        buffer_msg_line_offset + 1,
                        max_line_num_len + 1,
                    );
                }
            }

            buffer.append(buffer_msg_line_offset + i, text, sty.clone());
        }
    }

    pub(crate) fn draw_note_sep(
        &'a self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        line_idx: usize,
        col: usize,
        is_cont: bool,
    ) {
        let chr = conf.decor_style.note_seperator(is_cont);
        buffer.put_str(line_idx, col, chr, BufferedStyle::LineNum);
    }

    pub(crate) fn draw_col_sep_no_space(
        &'a self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        line_idx: usize,
        col: usize,
    ) {
        let char = conf.decor_style.col_seperator();

        buffer.put_char(line_idx, col, char, BufferedStyle::LineNum);
    }
}
