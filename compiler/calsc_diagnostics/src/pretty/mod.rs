use crate::{
    Diagnostic,
    emit::{DiagnosticEmitContext, DiagnosticEmitter},
    pretty::{parts::PrettiedDiagnostic, rendering::Decoration},
};

pub mod buff;
pub(crate) mod lines;
pub mod parts;
pub(crate) mod preproc;
pub mod rendering;
pub mod style;
pub(crate) mod title;

pub struct PrettyEmitter<'ctx> {
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
}

impl DiagnosticEmitter for PrettyEmitter<'_> {
    fn emit(&self, diags: &[&Diagnostic]) {
        let mut prettied_vec: Vec<PrettiedDiagnostic<'_>> = Vec::with_capacity(diags.len());
        diags
            .into_iter()
            .for_each(|diag| prettied_vec.push(PrettiedDiagnostic::from_diagnostic(&diag, self)));

        let str = self.render(
            &prettied_vec,
            &&rendering::RenderingConfig {
                anon_origin_line_nums: false,
                anon_snippet_line_nums: false,
                term_width: 50,
                decor_style: Decoration::Unicode,
            },
        );

        println!("{str}");
    }
}

impl<'a> PrettyEmitter<'a> {
    pub fn new(ctx: DiagnosticEmitContext<'a>) -> PrettyEmitter<'a> {
        Self { ctx }
    }
}

#[inline(always)]
pub(crate) fn overlaps(
    a_start: usize,
    a_end: usize,
    b_start: usize,
    b_end: usize,
    inclusive: bool,
) -> bool {
    let extra = usize::from(inclusive);

    (b_start..b_end + extra).contains(&a_start) || (a_start..a_end + extra).contains(&b_start)
}

fn num_decimal_digits(num: Option<usize>) -> usize {
    let Some(num) = num else {
        return 0;
    };

    num.ilog10() as usize + 1
}

pub(crate) fn str_width(s: &str) -> usize {
    s.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

pub(crate) fn char_width(ch: char) -> usize {
    match ch {
        '\t' => 4,
        _ => 1,
    }
}
