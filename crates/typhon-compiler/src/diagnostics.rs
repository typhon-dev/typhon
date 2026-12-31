//! Render compiler diagnostics to a caller-selected writer without inspecting the terminal.

use std::io::{self, Write};
use std::iter;
use std::path::Path;

use clap::builder::styling::{AnsiColor, Style};
use typhon_analyzer::analysis::{DeadCodeWarning, WarningSeverity};
use typhon_source::types::{Source, Span};
use unicode_width::UnicodeWidthStr as _;

use crate::pipeline::{Diagnostic, Stage};

/// Human-readable compiler diagnostics. The default style emits plain text.
#[derive(Clone, Copy, Debug, Default)]
pub struct Diagnostics {
    emphasis: Style,
    error: Style,
    fix: Style,
    location: Style,
    warning: Style,
}

impl Diagnostics {
    /// Select colored or plain output for this renderer.
    #[must_use]
    pub fn new(color: bool) -> Self {
        if !color {
            return Self::default();
        }

        Self {
            emphasis: Style::new().bold(),
            error: AnsiColor::Red.on_default().bold(),
            fix: AnsiColor::Green.on_default(),
            location: AnsiColor::Cyan.on_default(),
            warning: AnsiColor::Yellow.on_default(),
        }
    }

    /// Render a validated, half-open byte span. Only the first and last affected lines
    /// are needed for very large spans, such as an unsupported module or function.
    fn excerpt(
        &self,
        out: &mut impl Write,
        source: &Source<'_>,
        span: Span,
        indent: bool,
    ) -> io::Result<()> {
        let first = source.get_line_column(span.start).0;
        let last = source.get_line_column(span.end.saturating_sub(1).max(span.start)).0;
        let digits = last.to_string().len();
        let context = first.saturating_sub(1).max(1);
        let elide = last - first > 2;
        let through = if elide { first } else { last };

        for number in (context..=through).chain(elide.then_some(last)) {
            if elide && number == last {
                writeln!(out, "  …")?;
            }

            let offset = source.line_starts[number - 1];
            let raw = source.line_at_position(source.position_from_offset(offset));
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            let style = if number < first { self.location } else { self.error };

            write!(out, "  {style}{number:>digits$}{style:#}   ")?;

            if indent {
                let body = line.trim_start_matches([' ', '\t']);
                let prefix = &line[..line.len() - body.len()];
                let visible = expand(prefix, true);
                let counts = indentation_counts(prefix);

                writeln!(out, "{style}{visible}{style:#}{}{counts}", expand(body, false))?;

                continue;
            }

            writeln!(out, "{}", expand(line, false))?;

            if number >= first {
                let start = span.start.saturating_sub(offset).min(line.len());
                let end = span.end.saturating_sub(offset).min(line.len());
                let prefix = expand(&line[..start], false).width();
                let pad = digits + 5 + prefix;
                let width = expand(&line[..end], false).width().saturating_sub(prefix).max(1);
                let marker = "^".repeat(width);

                writeln!(out, "{:pad$}{style}{marker}{style:#}", "")?;
            }
        }

        Ok(())
    }

    /// Format a single analysis warning without a trailing newline.
    #[must_use]
    pub fn format_warning(&self, warning: &DeadCodeWarning) -> String {
        let (style, label) = match warning.severity {
            WarningSeverity::Info => (self.location, "info"),
            WarningSeverity::Warning => (self.warning, "warning"),
        };

        format!("{style}{label}{style:#}: {}", clean(&warning.message))
    }

    fn render(
        &self,
        out: &mut impl Write,
        path: &Path,
        source: &Source<'_>,
        error: &Diagnostic,
    ) -> io::Result<()> {
        let span = error.span.filter(|span| source.code.get(span.start..span.end).is_some());
        let mut location = clean(&path.to_string_lossy());

        if let Some(span) = span {
            let (line, _) = source.get_line_column(span.start);
            let column = source.code[source.line_starts[line - 1]..span.start].chars().count() + 1;

            location = format!("{location}:{line}:{column}");
        }

        let presentation = Presentation::from(error);
        let place = self.location;
        let severity = self.error;
        let title = self.emphasis;
        let code = presentation.code;

        writeln!(out, "{place}{location}{place:#}  {severity}error {code}{severity:#}")?;
        writeln!(out, "{title}{}{title:#}\n", clean(presentation.message))?;

        if let Some(span) = span {
            self.excerpt(out, source, span, presentation.indent)?;
            writeln!(out)?;
        }

        if let Some(hint) = presentation.hint {
            let style = self.fix;

            writeln!(out, "  {style}fix{style:#}  {}\n", clean(hint))?;
        }

        Ok(())
    }

    /// Write diagnostics for one source file, without a summary.
    ///
    /// ## Errors
    ///
    /// Returns the first error from the supplied writer.
    pub fn report(
        &self,
        out: &mut impl Write,
        path: &Path,
        source: &str,
        errors: &[Diagnostic],
    ) -> io::Result<()> {
        let text = Source::new(source);

        for error in errors {
            self.render(out, path, &text, error)?;
        }

        Ok(())
    }

    /// Write the total error count and the number of affected files.
    ///
    /// ## Errors
    ///
    /// Returns an error if the summary could not be written.
    pub fn summary(&self, out: &mut impl Write, errors: usize, files: usize) -> io::Result<()> {
        let style = self.error;
        let errors = quantity(errors, "error");
        let files = quantity(files, "file");

        writeln!(out, "{style}{errors}{style:#} in {files}")
    }
}

/// Keep display-specific wording out of the compiler's stage diagnostics.
struct Presentation<'message> {
    code: &'static str,
    hint: Option<&'static str>,
    indent: bool,
    message: &'message str,
}

impl<'message> From<&'message Diagnostic> for Presentation<'message> {
    fn from(error: &'message Diagnostic) -> Self {
        let message = error.message.as_str();
        let mut presentation = Self {
            code: match error.stage {
                Stage::Parsing => "T1000",
                Stage::Analysis => "T2000",
                Stage::Lowering => "T3000",
                Stage::Optimization => "T4000",
                Stage::Codegen => "T5000",
            },
            hint: None,
            indent: false,
            message,
        };

        // The request API retains stage and text, not individual lexer or analyzer variants.
        // Unknown diagnostics keep the stage code and original wording without a guessed fix.
        match error.stage {
            Stage::Parsing => {
                let syntax = message.strip_prefix("Invalid syntax: ").unwrap_or(message);

                presentation.message = syntax;

                if syntax == "Ambiguous indentation: inconsistent use of tabs and spaces" {
                    presentation.code = "T1001";
                    presentation.message = "Tabs and spaces disagree on the block depth";
                    presentation.hint = Some("Use consistent indentation throughout the block.");
                    presentation.indent = true;
                } else if syntax.starts_with("Inconsistent indentation: dedent to column ") {
                    presentation.code = "T1002";
                    presentation.hint = Some("Align this line with an enclosing block.");
                    presentation.indent = true;
                }
            }
            Stage::Analysis if message.starts_with("Return type mismatch: expected ") => {
                presentation.code = "T2001";
                presentation.hint =
                    Some(if message.starts_with("Return type mismatch: expected int, found ") {
                        "Return an int or change the return annotation."
                    } else {
                        "Return a value of the declared type or change the return annotation."
                    });
            }
            Stage::Analysis if message.starts_with("Undefined name '") => {
                presentation.code = "T2002";
                presentation.hint = Some("Check the spelling or define the name before using it.");
            }
            _ => {}
        }

        presentation
    }
}

/// Never interpret terminal control characters from filenames, messages or source text.
fn clean(text: &str) -> String {
    let mut result = String::new();

    for character in text.chars() {
        if character.is_control() {
            result.extend(character.escape_unicode());
        } else {
            result.push(character);
        }
    }

    result
}

/// Expand tabs at eight-cell stops, not at byte or character boundaries.
fn expand(line: &str, visible: bool) -> String {
    let mut result = String::new();
    let mut column = 0;

    for (index, segment) in line.split('\t').enumerate() {
        if index > 0 {
            let width = 8 - column % 8;

            result.push(if visible { '→' } else { ' ' });
            result.extend(iter::repeat_n(' ', width - 1));
            column += width;
        }

        let text = clean(segment);

        column += text.width();

        if visible {
            result.push_str(&text.replace(' ', "·"));
        } else {
            result.push_str(&text);
        }
    }

    result
}

fn indentation_counts(prefix: &str) -> String {
    let tabs = prefix.matches('\t').count();
    let spaces = prefix.len() - tabs;

    match (tabs, spaces) {
        (0, 0) => String::new(),
        (0, _) => format!("  {}", quantity(spaces, "space")),
        (_, 0) => format!("  {}", quantity(tabs, "tab")),
        _ => format!("  {}, {}", quantity(tabs, "tab"), quantity(spaces, "space")),
    }
}

fn quantity(count: usize, noun: &str) -> String {
    let suffix = if count == 1 { "" } else { "s" };

    format!("{count} {noun}{suffix}")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use typhon_source::types::{Source, Span};

    use super::Diagnostics;
    use crate::pipeline::{Diagnostic, Stage};

    #[test]
    fn report_and_summary_share_the_callers_writer() {
        let diagnostics = Diagnostics::default();
        let error = Diagnostic {
            message: "invalid statement".to_owned(),
            span: None,
            stage: Stage::Parsing,
        };
        let mut output = vec![];

        diagnostics.report(&mut output, Path::new("bad.ty"), "", &[error]).unwrap();
        diagnostics.summary(&mut output, 1, 1).unwrap();

        assert_eq!(output, b"bad.ty  error T1000\ninvalid statement\n\n1 error in 1 file\n");
    }

    #[test]
    fn writer_errors_propagate() {
        let diagnostics = Diagnostics::default();
        let error = Diagnostic { message: "failure".to_owned(), span: None, stage: Stage::Codegen };
        let mut output = &mut [0_u8; 1][..];

        assert!(diagnostics.report(&mut output, Path::new("bad.ty"), "", &[error]).is_err());
        assert!(diagnostics.summary(&mut output, 1, 1).is_err());
    }

    #[rstest::rstest]
    #[case::tab_and_wide("\t界x", 4, 5, "  1           界x\n                ^\n")]
    #[case::combining_mark("e\u{301}x", 3, 4, "  1   e\u{301}x\n       ^\n")]
    #[case::wide_span("界", 0, 3, "  1   界\n      ^^\n")]
    #[case::crlf("a\r\nb", 0, 4, "  1   a\n      ^\n  2   b\n      ^\n")]
    #[case::elided("a\nb\nc\nd", 0, 7, "  1   a\n      ^\n  …\n  4   d\n      ^\n")]
    #[case::exclusive_end("ab\ncd", 1, 3, "  1   ab\n       ^\n")]
    #[case::empty_at_end("x\n", 2, 2, "  1   x\n  2   \n      ^\n")]
    #[case::control("\x1bx", 1, 2, "  1   \\u{1b}x\n            ^\n")]
    fn excerpt_alignment(
        #[case] source: &str,
        #[case] start: usize,
        #[case] end: usize,
        #[case] expected: &str,
    ) {
        let mut output = vec![];

        Diagnostics::default()
            .excerpt(&mut output, &Source::new(source), Span::new(start, end), false)
            .unwrap();

        assert_eq!(String::from_utf8(output).unwrap(), expected);
    }

    #[rstest::rstest]
    #[case::unlocated(None, Stage::Codegen, "T5000")]
    #[case::beyond_end(Some(Span::new(0, 4)), Stage::Optimization, "T4000")]
    #[case::reversed(Some(Span::new(3, 0)), Stage::Lowering, "T3000")]
    #[case::inside_character(Some(Span::new(1, 2)), Stage::Analysis, "T2000")]
    fn invalid_spans_keep_the_message_without_an_excerpt(
        #[case] span: Option<Span>,
        #[case] stage: Stage,
        #[case] code: &str,
    ) {
        let error = Diagnostic { message: "unexpected input".to_owned(), span, stage };
        let mut output = vec![];

        Diagnostics::default()
            .render(&mut output, Path::new("bad.ty"), &Source::new("界"), &error)
            .unwrap();

        assert_eq!(
            String::from_utf8(output).unwrap(),
            format!("bad.ty  error {code}\nunexpected input\n\n")
        );
    }
}
