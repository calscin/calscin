use calsc_span::SpanContext;

use crate::Diagnostic;

pub trait DiagnosticEmitter {
    fn emit(&mut self, diag: &[&Diagnostic]);
}

pub struct DiagnosticEmitContext<'ctx> {
    pub spans: &'ctx SpanContext,
}

impl<'ctx> DiagnosticEmitContext<'ctx> {
    pub fn new(spans: &'ctx SpanContext) -> DiagnosticEmitContext<'ctx> {
        Self { spans }
    }
}
