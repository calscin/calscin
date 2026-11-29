//! Definitions for emitting diagnostics

use std::{fmt::Display, process};

use crate::{Diagnostic, DiagnosticEmitContext, fmt::DiagnosticFormat};

pub type DefaultEmitter = ReadableEmitter;

pub trait DiagEmitter {
    fn emit(diagnostic: Diagnostic, ctx: &DiagnosticEmitContext);
    fn emit_terminate(diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) -> !;
}

pub struct ReadableEmitter;

impl DiagEmitter for ReadableEmitter {
    fn emit(diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) {
        println!(
            "{}",
            DiagFmtWrapper {
                ctx,
                inner: diagnostic
            }
        )
    }

    fn emit_terminate(diagnostic: Diagnostic, ctx: &DiagnosticEmitContext) -> ! {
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

#[macro_export]
macro_rules! emit {
    ($diag: expr, $ctx: expr) => {
        <calsc_errs::emitter::DefaultEmitter as calsc_errs::emitter::DiagEmitter>::emit(
            $diag, $ctx,
        );
    };
}

#[macro_export]
macro_rules! emit_terminate {
    ($diag: expr, $ctx: expr) => {
        calsc_errs::emitter::DefaultEmitter::emit_terminate($diag, $ctx);
    };
}
