use crate::{
    Category,
    pretty::{
        PrettyEmitter,
        buff::PrettyBuffer,
        num_decimal_digits,
        parts::{PrettiedDiagnostic, TitleStyle},
        preproc::{PreprocPart, PreprocPrettied, Preprocessed},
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
    pub fn render(&'a self, diags: &'a [PrettiedDiagnostic<'a>], conf: &RenderingConfig) -> String {
        let Preprocessed {
            max_line_num,
            primary_path,
            prettieds,
        } = Preprocessed::preprocess(diags, self);

        let max_line_num_len = if conf.anon_snippet_line_nums {
            ANONYMIZED_LINE_NUM.len()
        } else {
            num_decimal_digits(max_line_num)
        };

        let mut out_string = String::new();
        let group_len = diags.len();

        for (
            diag_idx,
            PreprocPrettied {
                diag,
                primary_path,
                max_depth,
                parts,
            },
        ) in prettieds.into_iter().enumerate()
        {
            let mut buffer = PrettyBuffer::new();
            let level = diag.primary_cat.clone();
            let mut elem_iter = parts.into_iter().enumerate().peekable();

            // Render title (diag.title)
            {
                let peek = elem_iter.peek().map(|(_, s)| s);
                let is_peek_text = matches!(peek, Some(PreprocPart::Text(_)));

                let title_style = if diag.title.allows_styling() {
                    TitleStyle::Secondary
                } else {
                    TitleStyle::Primary
                };

                let buffer_msg_line_offset = buffer.num_lines();

                self.render_title(
                    conf,
                    TitleOrText::Title(&diag.title),
                    max_line_num_len,
                    &mut buffer,
                    title_style.clone(),
                    is_peek_text,
                    buffer_msg_line_offset,
                );

                let buffer_msg_line_offset = buffer.num_lines();

                if is_peek_text {
                    self.draw_col_sep_no_space(
                        conf,
                        &mut buffer,
                        buffer_msg_line_offset,
                        max_line_num_len + 1,
                    );
                }

                if peek.is_none()
                    && title_style == TitleStyle::Primary
                    && diag_idx == 0
                    && group_len > 1
                {
                    self.draw_col_sep_end(
                        conf,
                        &mut buffer,
                        buffer_msg_line_offset,
                        max_line_num_len + 1,
                    );
                }
            }

            let mut seen_primary = false;

            while let Some((i, part)) = elem_iter.next() {
                let peek = elem_iter.peek().map(|(_, s)| s);
                let is_first = i == 0;

                match part {
                    PreprocPart::Text(title) => {
                        let title_style = TitleStyle::Message;
                        let buffer_msg_line_offset = buffer.num_lines();

                        self.render_title(
                            conf,
                            TitleOrText::Text(title),
                            max_line_num_len,
                            &mut buffer,
                            title_style,
                            peek.is_some(),
                            buffer_msg_line_offset,
                        );
                    }

                    PreprocPart::AnnotatedSnippet(snippet, info) => todo!(),
                    PreprocPart::Padding(_) => {
                        let current_line = buffer.num_lines();

                        if peek.is_none() {
                            self.draw_col_sep_end(
                                conf,
                                &mut buffer,
                                current_line,
                                max_line_num_len + 1,
                            );
                        } else {
                            self.draw_col_sep_no_space(
                                conf,
                                &mut buffer,
                                current_line,
                                max_line_num_len + 1,
                            );
                        }
                    }
                }
            }

            buffer.render(&mut out_string, &level).unwrap();

            if diag_idx != group_len - 1 {
                out_string.push('\n');
            }
        }

        out_string
    }

    pub(crate) fn render_title(
        &'a self,
        conf: &RenderingConfig,
        title: TitleOrText<'a>,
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

    pub(crate) fn draw_col_sep_end(
        &'a self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        line_idx: usize,
        col: usize,
    ) {
        match conf.decor_style {
            Decoration::Ascii => {
                buffer.put_char(line_idx, col, '|', BufferedStyle::LineNum);
            }
            Decoration::Unicode => {
                buffer.put_char(line_idx, col, '╰', BufferedStyle::LineNum);
                buffer.put_char(line_idx, col + 1, '╴', BufferedStyle::LineNum);
            }
        }
    }
}

impl RenderingConfig {
    pub fn new(
        anon_origin_line_nums: bool,
        anon_snippet_line_nums: bool,
        term_width: usize,
        decor_style: Decoration,
    ) -> RenderingConfig {
        Self {
            anon_origin_line_nums,
            anon_snippet_line_nums,
            term_width,
            decor_style,
        }
    }

    pub fn normal() -> RenderingConfig {
        Self {
            anon_origin_line_nums: false,
            anon_snippet_line_nums: false,
            term_width: 50,
            decor_style: Decoration::Unicode,
        }
    }
}
