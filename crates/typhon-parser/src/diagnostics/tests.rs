//! Exact rendering contracts for parser diagnostic headers, spans, and source fallbacks.

use std::sync::Arc;

use typhon_source::types::{FileId, Position, SourceManager, SourceSpan};

use super::{Diagnostic, DiagnosticReporter};

#[test]
fn renders_missing_source_fallbacks() {
    let mut reporter = DiagnosticReporter::new(Arc::new(SourceManager::new()));
    let span = SourceSpan::new(Position::new(1, 1, 0), Position::new(1, 2, 1), FileId::new(99));

    reporter.add_diagnostic(Diagnostic::error("message".to_string(), span));

    assert_eq!(reporter.emit(), "error: message\n");
    assert_eq!(reporter.format_rustc_style(), "error: message\n\n");
}

#[rstest::rstest]
#[case::single_line_without_code(false, None, "^^")]
#[case::single_line_with_code(false, Some("E0001"), "^^")]
#[case::multiline_without_code(true, None, "^^^^^^^^^^")]
#[case::multiline_with_code(true, Some("E0001"), "^^^^^^^^^^")]
fn renders_source_diagnostics(
    #[case] multiline: bool,
    #[case] code: Option<&str>,
    #[case] underline: &str,
) {
    let mut source_manager = SourceManager::new();
    let file_id =
        source_manager.add_file("diagnostic.ty".to_string(), "value + item\n".to_string());
    let end = if multiline { Position::new(2, 1, 13) } else { Position::new(1, 5, 4) };
    let span = SourceSpan::new(Position::new(1, 3, 2), end, file_id);
    let mut diagnostic = Diagnostic::error("message".to_string(), span)
        .with_note("note text".to_string())
        .with_suggestion("suggestion text".to_string());
    let mut reporter = DiagnosticReporter::new(Arc::new(source_manager));
    let plain_code = code.map_or_else(String::new, |code| format!(" [{code}]"));
    let rustc_code = code.map_or_else(String::new, |code| format!("[{code}]"));

    diagnostic.code = code.map(str::to_string);
    reporter.add_diagnostic(diagnostic);

    assert_eq!(
        reporter.emit(),
        format!(
            "\x1b[31merror\x1b[0m{plain_code}: message at diagnostic.ty:1:3\n   1 | value + item\n     |   \x1b[31m{underline}\x1b[0m\nnote: note text\nsuggestion: suggestion text\n\n"
        )
    );
    assert_eq!(
        reporter.format_rustc_style(),
        format!(
            "\x1b[31merror\x1b[0m{rustc_code}: message\n  --> diagnostic.ty:1:3\n   |\n  1 | value + item\n    |   \x1b[31m{underline}\x1b[0m message\n   |\n   = note: note text\n   = suggestion: suggestion text\n\n"
        )
    );
}
