use calsc_span::SpanContext;

pub struct DiagnosticEmitContext<'ctx> {
    pub spans: &'ctx SpanContext,
}

impl<'ctx> DiagnosticEmitContext<'ctx> {
    pub fn new(spans: &'ctx SpanContext) -> DiagnosticEmitContext<'ctx> {
        Self { spans }
    }
}
