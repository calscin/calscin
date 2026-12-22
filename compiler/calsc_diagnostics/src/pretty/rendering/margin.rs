const PASSING: usize = 6;
const LONG_WHITESPACE: usize = 20;
const LONG_WHITESPACE_PADDING: usize = 4;

#[derive(Clone, Debug, PartialEq)]
pub struct Margin {
    pub whitespace_left: usize,
    pub span_left: usize,
    pub span_right: usize,
    pub computed_left: usize,
    pub computed_right: usize,
    pub term_width: usize,
    pub label_right: usize,
}

impl Margin {
    pub fn new(
        whitespace_left: usize,
        span_left: usize,
        span_right: usize,
        label_right: usize,
        term_width: usize,
        max_line_len: usize,
    ) -> Margin {
        let whitespace_left = whitespace_left.min(span_left);

        let mut m = Self {
            whitespace_left: whitespace_left.saturating_sub(PASSING),
            span_left: span_left.saturating_sub(PASSING),
            span_right: span_right + PASSING,
            computed_left: 0,
            computed_right: 0,
            term_width,
            label_right: label_right + PASSING,
        };

        m.compute(max_line_len);
        m
    }

    pub fn was_cut_left(&self) -> bool {
        self.computed_left > 0
    }

    fn compute(&mut self, max_line_len: usize) {
        self.computed_left = if self.whitespace_left > LONG_WHITESPACE {
            self.whitespace_left - (LONG_WHITESPACE - LONG_WHITESPACE_PADDING)
        } else {
            0
        };

        self.computed_right = max_line_len.max(self.computed_left);

        if self.computed_right - self.computed_left > self.term_width {
            if self.label_right.saturating_sub(self.whitespace_left) <= self.term_width
                && self.label_right >= self.whitespace_left
            {
                self.computed_left = self.whitespace_left;
                self.computed_right = self.computed_left + self.term_width
            } else if self.label_right - self.span_left <= self.term_width {
                let padding_left = (self.term_width - (self.label_right - self.span_left)) / 2;

                self.computed_left = self.span_left.saturating_add(padding_left);
                self.computed_right = self.computed_left + self.term_width;
            } else if self.span_right - self.span_left <= self.term_width {
                let padding_left = (self.term_width - (self.span_right - self.span_left)) / 5 * 2;

                self.computed_left = self.span_left.saturating_add(padding_left);
                self.computed_right = self.computed_left + self.term_width
            } else {
                self.computed_left = self.span_left;
                self.computed_right = self.span_right;
            }
        }
    }

    pub fn left(&self, line_len: usize) -> usize {
        self.computed_left.min(line_len)
    }

    pub fn right(&self, line_len: usize) -> usize {
        if line_len.saturating_sub(self.computed_left) <= self.term_width {
            line_len
        } else {
            line_len.min(self.computed_right)
        }
    }
}
