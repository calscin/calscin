//!
//! The actual rendering process within the Pretty emitter.
//!

// We allow this simply because rendering needs a lot of changing data and compacting it further would just add
// complexity
#![allow(clippy::too_many_arguments)]

use std::{
    cmp::{Ordering, Reverse},
    collections::BTreeMap,
    hint::unreachable_unchecked,
};

use crate::{
    Category,
    pretty::{
        PrettyEmitter,
        buff::PrettyBuffer,
        char_width,
        lines::{AnnotatedLineInfo, LineAnnotation, LineAnnotationType},
        num_decimal_digits,
        parts::{Origin, PrettiedDiagnostic, Snippet, TitleStyle},
        preproc::{PreprocPart, PreprocPrettied, Preprocessed},
        rendering::margin::Margin,
        str_width,
        style::BufferedStyle,
        title::{TitleLike, TitleOrText},
    },
};

pub(crate) mod margin;

pub(crate) const ANONYMIZED_LINE_NUM: &str = "LL";

/// The configuration for rendering using the Pretty Emitter.
pub struct RenderingConfig {
    /// Hide the line numbers (within the origin).
    pub(crate) anon_origin_line_nums: bool,

    /// Hide the line numbers (within the snippet).
    pub(crate) anon_snippet_line_nums: bool,

    /// The width of the current terminal.
    pub(crate) term_width: usize,

    /// The type of [`Decoration`] to use for rendering.
    /// This mainly decides of which *char set* to use for rendering.
    pub(crate) decor_style: Decoration,
}

/// The kind of charset to use for rendering.
#[derive(PartialEq, Eq)]
pub enum Decoration {
    /// Uses stricty ASCII characters
    Ascii,

    /// Uses Unicode characters for a more pleasing look.
    Unicode,
}

impl<'a> PrettyEmitter<'a> {
    /// Performs the rendering process, returning the output within a [`String`].
    pub fn render(&'a self, diags: &'a [PrettiedDiagnostic<'a>], conf: &RenderingConfig) -> String {
        let Preprocessed {
            max_line_num,
            primary_path: _,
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

                    PreprocPart::AnnotatedSnippet(snippet, info) => {
                        let is_primary = primary_path == snippet.path && !seen_primary;
                        seen_primary |= is_primary;

                        self.render_snippet_annotations(
                            conf,
                            &mut buffer,
                            max_line_num_len,
                            snippet,
                            is_primary,
                            &info,
                            max_depth,
                            peek.is_some() || (diag_idx == 0 && group_len > 1),
                            is_first,
                        );

                        if diag_idx == 0 {
                            let current_line = buffer.num_lines();

                            match peek {
                                Some(PreprocPart::Text(_)) => {
                                    self.draw_col_sep_no_space(
                                        conf,
                                        &mut buffer,
                                        current_line,
                                        max_line_num_len + 1,
                                    );
                                }

                                None if group_len > 1 => self.draw_col_sep_end(
                                    conf,
                                    &mut buffer,
                                    current_line,
                                    max_line_num_len + 1,
                                ),

                                _ => {}
                            }
                        }
                    }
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

    pub(crate) fn render_snippet_annotations(
        &'a self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        max_line_num_len: usize,
        snippet: &Snippet<'_>,
        is_primary: bool,
        annotated_lines: &[AnnotatedLineInfo<'_>],
        multiline_depth: usize,
        is_cont: bool,
        is_first: bool,
    ) {
        if let Some(mut origin) = snippet.to_origin() {
            if is_primary {
                if let Some(primary_line) = annotated_lines
                    .iter()
                    .find(|l| l.annotations.iter().any(LineAnnotation::is_primary))
                    .or(annotated_lines.iter().find(|l| !l.annotations.is_empty()))
                {
                    origin.line = Some(primary_line.line_index);
                    if let Some(first_annotation) = primary_line
                        .annotations
                        .iter()
                        .min_by_key(|a| (Reverse(a.is_primary()), a.start.char_ind))
                    {
                        origin.char_column = Some(first_annotation.start.char_ind + 1)
                    }
                }
            } else {
                let buffer_msg_line_offset = buffer.num_lines();

                self.draw_col_sep_no_space(
                    conf,
                    buffer,
                    buffer_msg_line_offset,
                    max_line_num_len + 1,
                );

                if let Some(first_line) = annotated_lines
                    .iter()
                    .find(|l| !l.annotations.is_empty())
                    .or(annotated_lines.first())
                {
                    origin.line = Some(first_line.line_index);
                    if let Some(first_annotation) = first_line.annotations.first() {
                        origin.char_column = Some(first_annotation.start.char_ind + 1)
                    }
                }
            }

            let buffer_msg_line_offset = buffer.num_lines();

            self.render_origin(
                conf,
                buffer,
                max_line_num_len,
                &origin,
                is_primary,
                is_first,
                false,
                buffer_msg_line_offset,
            );

            self.draw_col_sep_no_space(
                conf,
                buffer,
                buffer_msg_line_offset + 1,
                max_line_num_len + 1,
            );
        } else {
            let buffer_msg_line_offset = buffer.num_lines();

            if is_primary {
                if conf.decor_style == Decoration::Unicode {
                    buffer.put_str(
                        buffer_msg_line_offset,
                        max_line_num_len,
                        conf.decor_style.file_start(is_first, false),
                        BufferedStyle::LineNum,
                    );
                } else {
                    self.draw_col_sep_no_space(
                        conf,
                        buffer,
                        buffer_msg_line_offset,
                        max_line_num_len + 1,
                    );
                }
            } else {
                self.draw_col_sep_no_space(
                    conf,
                    buffer,
                    buffer_msg_line_offset,
                    max_line_num_len + 1,
                );

                buffer.put_str(
                    buffer_msg_line_offset + 1,
                    max_line_num_len,
                    conf.decor_style.secondary_file_start(),
                    BufferedStyle::LineNum,
                );
            }
        }

        let mut multilines: Vec<(usize, BufferedStyle)> = Vec::new();

        let mut whitespace_margin = usize::MAX;

        for line_info in annotated_lines {
            let leading_whitespace = line_info
                .line
                .chars()
                .take_while(|c| c.is_whitespace())
                .map(|c| if c == '\t' { 4 } else { 1 })
                .sum();

            if line_info.line.chars().any(|c| !c.is_whitespace()) {
                whitespace_margin = whitespace_margin.min(leading_whitespace);
            }
        }

        if whitespace_margin == usize::MAX {
            whitespace_margin = 0;
        }

        let mut span_left_margin = usize::MAX;

        for line_info in annotated_lines {
            for ann in &line_info.annotations {
                if matches!(ann.t, LineAnnotationType::MultiL(_)) {
                    continue;
                }

                span_left_margin = span_left_margin.min(ann.start.display_col());
                span_left_margin = span_left_margin.min(ann.end.display_col());
            }
        }

        if span_left_margin == usize::MAX {
            span_left_margin = 0;
        }

        let mut span_right_margin = 0;
        let mut label_right_margin = 0;
        let mut max_line_len = 0;

        for line_info in annotated_lines {
            max_line_len = max_line_len.max(str_width(line_info.line));

            for ann in &line_info.annotations {
                span_right_margin = span_right_margin.max(ann.start.display_col());
                span_right_margin = span_right_margin.max(ann.end.display_col());

                let label_right = ann.label.as_ref().map_or(0, |l| str_width(l) + 1);
                label_right_margin = label_right_margin.max(ann.end.display_col() + label_right)
            }
        }

        let width_offset = 3 + max_line_num_len;
        let code_offset = if multiline_depth == 0 {
            width_offset
        } else {
            width_offset + multiline_depth + 1
        };

        let column_width = conf.term_width.saturating_sub(code_offset);

        let margin = Margin::new(
            whitespace_margin,
            span_left_margin,
            span_right_margin,
            label_right_margin,
            column_width,
            max_line_len,
        );

        for annotated_line_idx in 0..annotated_lines.len() {
            let previous_buffer_line = buffer.num_lines();

            let depths = self.render_source_line(
                conf,
                &annotated_lines[annotated_line_idx],
                buffer,
                width_offset,
                code_offset,
                max_line_num_len,
                margin.clone(),
                !is_cont && annotated_line_idx + 1 == annotated_lines.len(),
                snippet.number_lines,
            );

            let mut to_add = BTreeMap::new();

            for (depth, style) in depths {
                if let Some(index) = multilines.iter().position(|(d, _)| d == &depth) {
                    multilines.swap_remove(index);
                } else {
                    to_add.insert(depth, style);
                }
            }

            for (depth, style) in &multilines {
                for line in previous_buffer_line..buffer.num_lines() {
                    self.draw_multiline_line(
                        conf,
                        buffer,
                        line,
                        width_offset,
                        *depth,
                        style.clone(),
                        false,
                    );
                }
            }

            if annotated_line_idx < (annotated_lines.len() - 1) {
                let line_idx_delta = annotated_lines[annotated_line_idx + 1].line_index
                    - annotated_lines[annotated_line_idx].line_index;

                match line_idx_delta.cmp(&2) {
                    Ordering::Greater => {
                        let last_buffer_line_num = buffer.num_lines();

                        self.draw_line_sep(conf, buffer, last_buffer_line_num, width_offset);

                        for (depth, style) in &multilines {
                            self.draw_multiline_line(
                                conf,
                                buffer,
                                last_buffer_line_num,
                                width_offset,
                                *depth,
                                style.clone(),
                                true,
                            );
                        }

                        if let Some(line) = annotated_lines.get(annotated_line_idx) {
                            for ann in &line.annotations {
                                if let LineAnnotationType::MultiStart(pos) = ann.t {
                                    self.draw_multiline_line(
                                        conf,
                                        buffer,
                                        last_buffer_line_num,
                                        width_offset,
                                        pos,
                                        if ann.is_primary() {
                                            BufferedStyle::UnderlinePrimary
                                        } else {
                                            BufferedStyle::UnderlineSecondary
                                        },
                                        true,
                                    );
                                }
                            }
                        }
                    }

                    Ordering::Equal => {
                        let file = self.ctx.spans.source_map.file(snippet.source_fidx);
                        let unannot_line =
                            file.line_str(annotated_lines[annotated_line_idx].line_index + 1);

                        let last_buffer_line_num = buffer.num_lines();

                        self.draw_line(
                            conf,
                            buffer,
                            unannot_line,
                            annotated_lines[annotated_line_idx + 1].line_index - 1,
                            last_buffer_line_num,
                            width_offset,
                            code_offset,
                            max_line_num_len,
                            margin.clone(),
                            snippet.number_lines,
                        );

                        for (depth, style) in &multilines {
                            self.draw_multiline_line(
                                conf,
                                buffer,
                                last_buffer_line_num,
                                width_offset,
                                *depth,
                                style.clone(),
                                false,
                            );
                        }

                        if let Some(line) = annotated_lines.get(annotated_line_idx) {
                            for ann in &line.annotations {
                                if let LineAnnotationType::MultiStart(pos) = ann.t {
                                    self.draw_multiline_line(
                                        conf,
                                        buffer,
                                        last_buffer_line_num,
                                        width_offset,
                                        pos,
                                        if ann.is_primary() {
                                            BufferedStyle::UnderlinePrimary
                                        } else {
                                            BufferedStyle::UnderlineSecondary
                                        },
                                        false,
                                    );
                                }
                            }
                        }
                    }
                    Ordering::Less => {}
                }
            }

            multilines.extend(to_add);
        }
    }

    pub(crate) fn render_origin(
        &'a self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        max_line_num_len: usize,
        origin: &Origin<'_>,
        is_primary: bool,
        is_first: bool,
        alone: bool,
        buffer_msg_line_offset: usize,
    ) {
        for _ in 0..max_line_num_len {
            buffer.append(buffer_msg_line_offset, " ", BufferedStyle::NoStyle);
        }

        if is_primary {
            buffer.append(
                buffer_msg_line_offset,
                conf.decor_style.file_start(is_first, alone),
                BufferedStyle::LineNum,
            );
        } else {
            buffer.append(
                buffer_msg_line_offset,
                conf.decor_style.secondary_file_start(),
                BufferedStyle::LineNum,
            );
        }

        let str = origin.format(conf.anon_origin_line_nums);
        buffer.append(buffer_msg_line_offset, &str, BufferedStyle::LineAndCol);
    }

    pub(crate) fn render_source_line(
        &self,
        conf: &RenderingConfig,
        line_info: &AnnotatedLineInfo<'_>,
        buffer: &mut PrettyBuffer,
        width_offset: usize,
        code_offset: usize,
        max_line_num_len: usize,
        margin: Margin,
        close_window: bool,
        line_numbering: bool,
    ) -> Vec<(usize, BufferedStyle)> {
        let source_string = line_info.line; // If weird, we remove whitespaces

        let line_offset = buffer.num_lines();

        let left = self.draw_line(
            conf,
            buffer,
            source_string,
            line_info.line_index,
            line_offset,
            width_offset,
            code_offset,
            max_line_num_len,
            margin.clone(),
            line_numbering,
        );

        if line_info.annotations.is_empty() {
            if close_window {
                self.draw_col_sep_end(conf, buffer, line_offset + 1, width_offset - 2);
            }
            return vec![];
        }

        let mut buffer_ops = vec![];
        let mut annotations = vec![];
        let mut short_start = true;

        for annotation in &line_info.annotations {
            if let LineAnnotationType::MultiStart(depth) = annotation.t {
                if source_string
                    .chars()
                    .take(annotation.start.display_col())
                    .all(char::is_whitespace)
                {
                    let uline = conf.decor_style.underline(annotation.is_primary());
                    let char = uline.multiline_whole_line;

                    annotations.push((depth, uline.style.clone()));
                    buffer_ops.push((line_offset, width_offset + depth - 1, char, uline.style));
                } else {
                    short_start = false;
                    break;
                }
            } else if let LineAnnotationType::MultiL(_) = annotation.t {
            } else {
                short_start = false;
                break;
            }
        }

        if short_start {
            for (y, x, c, s) in buffer_ops {
                buffer.put_char(y, x, c, s);
            }

            return annotations;
        }

        let mut annotations = line_info.annotations.clone();
        annotations.sort_by_key(|a| Reverse((a.start.display_col(), a.start.char_ind)));

        let mut overlap = vec![false; annotations.len()];
        let mut annotation_positions = vec![];
        let mut line_len: usize = 0;
        let mut p = 0;

        for (i, annotation) in annotations.iter().enumerate() {
            for (j, next) in annotations.iter().enumerate() {
                if next.overlaps(annotation, 0) && j > 1 {
                    overlap[i] = true;
                    overlap[j] = true;
                }

                if next.overlaps(annotation, 0) && annotation.label.is_some() && j > i && p == 0 {
                    if next.start.display_col() == annotation.start.display_col()
                        && next.start.char_ind == annotation.start.char_ind
                        && next.end.display_col() == annotation.end.display_col()
                        && next.end.char_ind == annotation.end.char_ind
                        && next.label.is_none()
                    {
                        continue;
                    }

                    p += 1;
                    break;
                }
            }
            annotation_positions.push((p, annotation));
            for (j, next) in annotations.iter().enumerate() {
                if j > i {
                    let l = next.label.as_ref().map_or(0, |label| label.len() + 2);

                    if (next.overlaps(annotation, l)
                        && annotation.label.is_some()
                        && next.label.is_some())
                        || (annotation.takes_space() && next.label.is_some())
                        || (annotation.label.is_some() && next.takes_space())
                        || (annotation.takes_space() && next.takes_space())
                        || (next.overlaps(annotation, l)
                            && (next.end.display_col(), next.end.char_ind)
                                <= (annotation.end.display_col(), annotation.end.char_ind)
                            && next.label.is_some()
                            && p == 0)
                    {
                        p += 1;
                        break;
                    }
                }
            }
            line_len = line_len.max(p);
        }

        if line_len != 0 {
            line_len += 1;
        }

        if line_info.annotations.iter().all(LineAnnotation::is_line) {
            return vec![];
        }

        if annotation_positions
            .iter()
            .all(|(_, ann)| matches!(ann.t, LineAnnotationType::MultiStart(_)))
            && let Some(max_pos) = annotation_positions.iter().map(|(pos, _)| *pos).max()
        {
            for (pos, _) in &mut annotation_positions {
                *pos = max_pos - *pos;
            }

            line_len = line_len.saturating_sub(1);
        }

        for pos in 0..=line_len {
            self.draw_col_sep_no_space(conf, buffer, line_offset + pos + 1, width_offset - 2);
        }
        if close_window {
            self.draw_col_sep_end(conf, buffer, line_offset + line_len + 1, width_offset - 2);
        }

        for &(pos, annotation) in &annotation_positions {
            let underline = conf.decor_style.underline(annotation.is_primary());
            let pos = pos + 1;

            match annotation.t {
                LineAnnotationType::MultiStart(depth) | LineAnnotationType::MultiEnd(depth) => {
                    self.draw_range(
                        buffer,
                        underline.multiline_horizontal,
                        line_offset + pos,
                        width_offset + depth,
                        (code_offset + annotation.start.display_col()).saturating_sub(left),
                        underline.style,
                    );
                }

                _ if annotation.highlight => {
                    buffer.range_set_styling(
                        line_offset,
                        (code_offset + annotation.start.char_ind).saturating_sub(left),
                        (code_offset + annotation.end.char_ind).saturating_sub(left),
                        underline.style,
                        annotation.is_primary(),
                    );
                }

                _ => {}
            }
        }

        for &(pos, annotation) in &annotation_positions {
            let underline = conf.decor_style.underline(annotation.is_primary());
            let pos = pos + 1;

            if pos > 1 && (annotation.label.is_some() || annotation.takes_space()) {
                for p in line_offset + 1..=line_offset + pos {
                    buffer.put_char(
                        p,
                        (code_offset + annotation.start.display_col()).saturating_sub(left),
                        match annotation.t {
                            LineAnnotationType::MultiL(_) => underline.multiline_vertical,
                            _ => underline.vertical_text_line,
                        },
                        underline.style.clone(),
                    );
                }

                if let LineAnnotationType::MultiStart(_) = annotation.t {
                    buffer.put_char(
                        line_offset + pos,
                        (code_offset + annotation.start.display_col()).saturating_sub(left),
                        underline.bottom_right,
                        underline.style.clone(),
                    );
                }

                if let LineAnnotationType::MultiEnd(_) = annotation.t
                    && annotation.label.is_some()
                {
                    buffer.put_char(
                        line_offset + pos,
                        (code_offset + annotation.start.display_col()).saturating_sub(left),
                        underline.multiline_bottom_right_with_text,
                        underline.style.clone(),
                    );
                }
            }

            match annotation.t {
                LineAnnotationType::MultiStart(depth) => {
                    buffer.put_char(
                        line_offset + pos,
                        width_offset + depth - 1,
                        underline.top_left,
                        underline.style.clone(),
                    );

                    for p in line_offset + pos + 1..line_offset + line_len + 2 {
                        buffer.put_char(
                            p,
                            width_offset + depth - 1,
                            underline.multiline_vertical,
                            underline.style.clone(),
                        );
                    }
                }

                LineAnnotationType::MultiEnd(depth) => {
                    for p in line_offset..line_offset + pos {
                        buffer.put_char(
                            p,
                            width_offset + depth - 1,
                            underline.multiline_vertical,
                            underline.style.clone(),
                        );
                    }

                    buffer.put_char(
                        line_offset + pos,
                        width_offset + depth - 1,
                        underline.bottom_left,
                        underline.style,
                    );
                }

                _ => {}
            }
        }

        for &(pos, annotation) in &annotation_positions {
            let style = if annotation.is_primary() {
                BufferedStyle::LabelPrimary
            } else {
                BufferedStyle::LabelSecondary
            };

            let (pos, col) = if pos == 0 {
                if annotation.end.display_col() == 0 {
                    (
                        pos + 1,
                        (annotation.end.display_col() + 2).saturating_sub(left),
                    )
                } else {
                    (
                        pos + 1,
                        (annotation.end.display_col() + 1).saturating_sub(left),
                    )
                }
            } else {
                (pos + 2, annotation.start.display_col().saturating_sub(left))
            };

            if let Some(label) = &annotation.label {
                buffer.put_str(line_offset + pos, code_offset + col, label, style);
            }
        }

        annotation_positions.sort_by_key(|(_, ann)| (Reverse(ann.len()), ann.is_primary()));

        for &(pos, annotation) in &annotation_positions {
            let uline = conf.decor_style.underline(annotation.is_primary());

            for p in annotation.start.display_col()..annotation.end.display_col() {
                buffer.put_char(
                    line_offset + 1,
                    (code_offset + p).saturating_sub(left),
                    uline.underline,
                    uline.style.clone(),
                );
            }

            let is_start_or_end = matches!(
                annotation.t,
                LineAnnotationType::MultiStart(_) | LineAnnotationType::MultiEnd(_)
            );

            if pos == 0 && is_start_or_end {
                buffer.put_char(
                    line_offset + 1,
                    (code_offset + annotation.start.display_col()).saturating_sub(left),
                    match annotation.t {
                        LineAnnotationType::MultiStart(_) => uline.top_right_flat,
                        LineAnnotationType::MultiEnd(_) => uline.multiline_end_same_line,
                        _ => unsafe { unreachable_unchecked() },
                    },
                    uline.style,
                );
            } else if pos != 0 && is_start_or_end {
                buffer.put_char(
                    line_offset + 1,
                    (code_offset + annotation.start.display_col()).saturating_sub(left),
                    match annotation.t {
                        LineAnnotationType::MultiStart(_) => uline.multiline_start_down,
                        LineAnnotationType::MultiEnd(_) => uline.multiline_end_up,
                        _ => unsafe { unreachable_unchecked() },
                    },
                    uline.style,
                );
            } else if pos != 0 && annotation.label.is_some() {
                buffer.put_char(
                    line_offset + 1,
                    (code_offset + annotation.start.display_col()).saturating_sub(left),
                    uline.label_start,
                    uline.style,
                );
            }
        }

        for (i, (_pos, annotation)) in annotation_positions.iter().enumerate() {
            if overlap[i] {
                continue;
            }

            let LineAnnotationType::Singleline = annotation.t else {
                continue;
            };

            let width = annotation.end.display_col() - annotation.start.display_col();

            static MIN_PAD: usize = 5;

            let margin_width = str_width(conf.decor_style.margin());

            if width > margin.term_width * 2 && width > (MIN_PAD * 2 + margin_width) {
                let pad = MIN_PAD.max(margin.term_width / 3);

                let replace_start =
                    code_offset + (annotation.start.display_col() + pad).saturating_sub(left);
                let replace_end =
                    code_offset + (annotation.end.display_col() - pad).saturating_sub(left);

                buffer.replace(
                    line_offset,
                    replace_start,
                    replace_end,
                    conf.decor_style.margin(),
                    BufferedStyle::LineNum,
                );

                buffer.replace(
                    line_offset + 1,
                    replace_start,
                    replace_end,
                    conf.decor_style.margin(),
                    BufferedStyle::LineNum,
                );
            }
        }

        annotation_positions
            .iter()
            .filter_map(|&(_, annotation)| match annotation.t {
                LineAnnotationType::MultiStart(p) | LineAnnotationType::MultiEnd(p) => {
                    let style = if annotation.is_primary() {
                        BufferedStyle::LabelPrimary
                    } else {
                        BufferedStyle::LabelSecondary
                    };

                    Some((p, style))
                }

                _ => None,
            })
            .collect::<Vec<_>>()
    }

    pub(crate) fn draw_range(
        &self,
        buffer: &mut PrettyBuffer,
        symbol: char,
        line_idx: usize,
        col_from: usize,
        col_to: usize,
        style: BufferedStyle,
    ) {
        for col in col_from..col_to {
            buffer.put_char(line_idx, col, symbol, style.clone());
        }
    }

    pub(crate) fn draw_line(
        &self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        source_string: &str,
        line_idx: usize,
        line_offset: usize,
        width_offset: usize,
        code_offset: usize,
        max_line_num_len: usize,
        margin: Margin,
        line_numbering: bool,
    ) -> usize {
        debug_assert!(!source_string.contains('\t'));
        let line_len = str_width(source_string);

        let mut left = margin.left(line_len);
        let right = margin.right(line_len);

        let mut taken = 0;
        let mut skipped = 0;

        let code: String = source_string
            .chars()
            .skip_while(|char| {
                let w = char_width(*char);

                if skipped < left {
                    skipped += w;
                    true
                } else {
                    false
                }
            })
            .take_while(|char| {
                taken += char_width(*char);
                taken <= (right - left)
            })
            .collect();

        if skipped > left {
            left = skipped;
        }

        let placeholder = conf.decor_style.margin();
        let padding = str_width(placeholder);

        let (width_taken, bytes_taken) = if margin.was_cut_left() {
            let mut bytes_taken = 0;
            let mut width_taken = 0;

            for ch in code.chars() {
                width_taken += char_width(ch);
                bytes_taken += ch.len_utf8();

                if width_taken >= padding {
                    break;
                }
            }

            buffer.put_str(
                line_offset,
                code_offset,
                placeholder,
                BufferedStyle::LineNum,
            );
            (width_taken, bytes_taken)
        } else {
            (0, 0)
        };

        buffer.put_str(
            line_offset,
            code_offset + width_taken,
            &code[bytes_taken..],
            BufferedStyle::Quotation,
        );

        if line_len > right {
            let mut char_taken = 0;
            let mut width_taken_inner = 0;

            for char in code.chars().rev() {
                width_taken_inner += char_width(char);
                char_taken += 1;

                if width_taken_inner >= padding {
                    break;
                }
            }

            buffer.put_str(
                line_offset,
                code_offset + width_taken + code[bytes_taken..].chars().count() - char_taken,
                placeholder,
                BufferedStyle::LineNum,
            );
        }

        buffer.put_str(
            line_offset,
            0,
            &self.maybe_anon(conf, line_idx, max_line_num_len, line_numbering),
            BufferedStyle::LineNum,
        );

        self.draw_col_sep_no_space(conf, buffer, line_offset, width_offset - 2);

        left
    }

    pub(crate) fn maybe_anon(
        &self,
        conf: &RenderingConfig,
        line_num: usize,
        max_line_num_len: usize,
        line_numbering: bool,
    ) -> String {
        let line_num: String = if line_numbering && !conf.anon_snippet_line_nums {
            line_num.to_string()
        } else {
            String::new()
        };

        format!(
            "{:>max_line_num_len$}",
            if !line_numbering {
                ""
            } else if conf.anon_snippet_line_nums {
                ANONYMIZED_LINE_NUM
            } else {
                &line_num
            }
        )
    }

    pub(crate) fn draw_multiline_line(
        &self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        line_idx: usize,
        offset: usize,
        depth: usize,
        style: BufferedStyle,
        elided: bool,
    ) {
        let char = match (&style, &conf.decor_style) {
            (BufferedStyle::UnderlinePrimary | BufferedStyle::LabelPrimary, Decoration::Ascii) => {
                '|'
            }
            (_, Decoration::Ascii) => '|',
            (
                BufferedStyle::UnderlinePrimary | BufferedStyle::LabelPrimary,
                Decoration::Unicode,
            ) => {
                if elided {
                    '┇'
                } else {
                    '┃'
                }
            }
            (_, Decoration::Unicode) => {
                if elided {
                    '┆'
                } else {
                    '│'
                }
            }
        };

        buffer.put_char(line_idx, offset + depth - 1, char, style);
    }

    pub(crate) fn draw_line_sep(
        &self,
        conf: &RenderingConfig,
        buffer: &mut PrettyBuffer,
        line_idx: usize,
        col: usize,
    ) {
        let (column, dots) = match conf.decor_style {
            Decoration::Ascii => (0, "..."),
            Decoration::Unicode => (col - 2, "┆"),
        };

        buffer.put_str(line_idx, column, dots, BufferedStyle::LineNum);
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
    /// Creates a new rendering configuration.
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

    /// Creates the *default* rendering configuration.
    pub fn normal() -> RenderingConfig {
        Self {
            anon_origin_line_nums: false,
            anon_snippet_line_nums: false,
            term_width: 50,
            decor_style: Decoration::Unicode,
        }
    }
}
