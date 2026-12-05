use crate::emit::DiagnosticEmitContext;

pub mod buff;
pub(crate) mod lines;
pub mod parts;
pub(crate) mod preproc;
pub mod rendering;
pub mod style;

pub struct PrettyEmitter<'ctx> {
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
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
