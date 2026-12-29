//! Parser diagnostics and reporting API.

mod error;
mod helpers;
mod reporter;

#[cfg(test)]
mod tests;

pub use error::{Diagnostic, DiagnosticLevel, ParseError, ParseErrorBuilder, ParseResult};
pub use helpers::{
    expected_found_error,
    invalid_error,
    missing_error,
    redefinition_error,
    undefined_error,
    unexpected_eof_error,
};
pub use reporter::{DiagnosticReporter, format_error_context, format_with_line_numbers};
