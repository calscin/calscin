use crate::emit::DiagnosticEmitContext;

pub(crate) mod lines;
pub mod parts;
pub(crate) mod preproc;
pub mod rendering;

pub struct PrettyEmitter<'ctx> {
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
}
