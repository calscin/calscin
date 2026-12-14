//!
//! Collection of procedural macros used within the Calscin compiler.
//! These include things like diagnostic macros and more.
//!

#![warn(missing_docs)]

use proc_macro::TokenStream;

mod diagnostics;

/// The derive macro to implement the [`IntoDiagnostic`](calsc_diagnostics::IntoDiagnostic) trait on your struct.
///
/// # List of `struct global` attributes
/// ## `#[code]` attribute
///
/// The `code` attribute can be used to determine the error code of the diagnostic.
/// It has the following required properties:
/// - `id = <int lit>`: Defines the numeric ID.
///
/// Additionally, these optional properties:
/// - `category(<cat>)`: Defines the category, where `cat` is a category keyword [^catkwd]. Do not use `hide` with this one.
/// - `hide`: Defines the category to be [`Category::Hide`](calsc_diagnostics::Category::Hide). Do not use with `category`.
///
/// **Only one code attribute is allowed per struct / variant. Is required**
///
///## `#[title = <fmt str lit>]`
///
/// The `title` attribute defines the title of the Diagnostic.
/// You can use formatting within it.
///
/// **Only one title attribute is allowed per struct / variant. Is required**
///
/// ## `#[message]`
///
/// The `message` attribute appends a Diagnostic message to the current diagnostic.
/// It has the following required properties:
/// - `msg(<fmt str lit>)`: The text message
/// - `category(<cat>)`: Defines the category of the message, where `cat` is a category keyword [^catkwd] with hide included.
///
/// ## `#[aborts]`
///
/// Makes the Diagnotic abort upon emition regardless of category.
///
/// **Only one aborts attribute is allowed per struct / variant**
///
/// # List of `field` attributes
/// ## `#[primary_span]` attribute
///
/// This attribute declares the field as a field representing a **primary span** within the Diagnostic.
///
/// ## `#[ctx_span(<fmt str lit>)]`
///
/// This attribute declares the field as a field representing a **context span** within the Diagnostic.
/// It creates it from a *SpannedSource* and applies the `fmt str lit` as it's label.
///
/// ## `#[child]` attributes
///
/// This attribute declares the field as a field containing a sub diagnostic / child diagnostic.
///
/// [^catkwd]: Identifiers representing each a category / level. These being: `bug`, `error`, `warning`, `info` and potentially `hide`.
///
#[proc_macro_derive(
    Diagnostic,
    attributes(
        // code related
        code,
        id,
        category,
        hide,

        // category
        bug,
        error,
        warning,
        info,

        aborts,
        title,
        message,

        // body
        primary_span,
        ctx_span,
        child
    )
)]
pub fn diagnostic_derive_macro(input: TokenStream) -> TokenStream {
    match diagnostics::diagnostic_derive_macro(input) {
        Ok(v) => v,
        Err(e) => e.into_compile_error().into(),
    }
}

/// The derive macro to implement the [`IntoChildDiagnostic`](calsc_diagnostics::IntoChildDiagnostic) trait on your struct.
///
/// # List of `struct global` attributes
///
/// ## `#[category(<cat>)]`
///
/// This attribute defines the global category of the child diagnostic. Where `cat` is a category keyword [^catkwd].
///
/// **Maximum of one category attribute is allowed per struct / variant**
///
/// Not providing such attribute will result in [`Category::CategoryLess`](calsc_diagnostics::Category::CategoryLess) being used.
///
/// ## `#[message]`
///
/// The `message` attribute appends a Diagnostic message to the current diagnostic.
/// It has the following required properties:
/// - `msg(<fmt str lit>)`: The text message
/// - `category(<cat>)`: Defines the category of the message, where `cat` is a category keyword [^catkwd] with hide included.
///
/// # List of `field` attributes
///
/// ## `#[primary_span]`
/// This attribute declares the field as a field represent a **primary span** within the Child
/// Diagnostic.
///
/// ## `#[ctx_span(<fmt str lit>)]`
/// This attribute declares the field as a field representing a **context span** within the
/// Child Diagnostic. It creates it from a *SpannedSource* and applies the `fmt str lit` as it's
/// label.
///
/// [^catkwd]: Identifiers representing each a category / level. These being: `bug`, `error`, `warning`, `info` and potentially `hide`.
///
#[proc_macro_derive(ChildDiagnostic, attributes(
    category,

    // category
    bug,
    error,
    warning,
    info,
    hide,
    none,

    message,
    msg,

    primary_span,
    ctx_span
))]
pub fn diagnostic_child_derive_macro(input: TokenStream) -> TokenStream {
    match diagnostics::child::child_diagnostic_derive_macro(input) {
        Ok(v) => v,
        Err(e) => e.into_compile_error().into(),
    }
}
