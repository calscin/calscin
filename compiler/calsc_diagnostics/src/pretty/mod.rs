use crate::emit::DiagnosticEmitContext;

pub mod parts;

pub struct PrettyEmitter<'ctx> {
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
}
