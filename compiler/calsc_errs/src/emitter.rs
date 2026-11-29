//! Definitions for emitting diagnostics

use std::{fmt::Display, process};

use crate::{Diagnostic, DiagnosticEmitContext, fmt::DiagnosticFormat};

pub type DefaultEmitter = ReadableEmitter;

pub trait DiagEmitter {
    fn emit(&self, diagnostic: Diagnostic, ctx: &DiagnosticEmitContext);
    fn emit_terminate(&self, diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) -> !;
}

pub struct ReadableEmitter;

impl DiagEmitter for ReadableEmitter {
    fn emit(&self, diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) {
        println!(
            "{}",
            DiagFmtWrapper {
                ctx,
                inner: diagnostic
            }
        )
    }

    fn emit_terminate(&self, diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) -> ! {
        println!(
            "{}",
            DiagFmtWrapper {
                ctx,
                inner: diagnostic
            }
        );
        process::exit(-1)
    }
}

struct DiagFmtWrapper<'a, K> {
    pub ctx: &'a DiagnosticEmitContext,
    pub inner: K,
}

impl<'a, K: DiagnosticFormat> Display for DiagFmtWrapper<'a, K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner.diagnostic_fmt(self.ctx, f)
    }
}
