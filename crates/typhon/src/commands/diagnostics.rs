//! Render compiler errors even when logging is disabled.

use std::io::{self, Write as _};
use std::path::Path;

use typhon_compiler::pipeline::{Diagnostic, Stage};
use typhon_source::types::Source;

/// Render each message with a source excerpt when its byte range is valid.
pub(super) fn report(path: &Path, source: &str, errors: &[Diagnostic]) -> io::Result<()> {
    let text = Source::new(source);
    let mut stderr = io::stderr().lock();

    for error in errors {
        let stage = match error.stage {
            Stage::Analysis => "analysis",
            Stage::Codegen => "code generation",
            Stage::Lowering => "lowering",
            Stage::Optimization => "optimization",
            Stage::Parsing => "parsing",
        };
        let Some(span) = error.span.filter(|span| source.get(span.start..span.end).is_some())
        else {
            writeln!(stderr, "{}: {stage} error: {}", path.display(), error.message)?;

            continue;
        };
        let start = text.position_from_offset(span.start);
        let line = text.line_at_position(start);
        let prefix = &line[..start.column - 1];
        let column = prefix.chars().count() + 1;
        let length = source[span.start..span.end]
            .lines()
            .next()
            .map_or(1, |part| part.chars().count().max(1));

        writeln!(
            stderr,
            "{}:{}:{column}: {stage} error: {}",
            path.display(),
            start.line,
            error.message
        )?;
        writeln!(stderr, "  | {line}")?;
        writeln!(stderr, "  | {}{}", " ".repeat(column - 1), "^".repeat(length))?;
    }

    Ok(())
}
