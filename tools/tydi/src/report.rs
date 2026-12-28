//! Versioned, deterministic diagnostics shared by the command's human and JSON renderers.

use std::{borrow, collections, io, ops, path};

use annotate_snippets::renderer::DEFAULT_EMPHASIS_STYLE;
use annotate_snippets::{AnnotationKind, Group, Level, Renderer, Snippet};
use serde::Serialize;
use similar::TextDiff;

use crate::config::Config;
use crate::policy::Severity;
use crate::rules::{self, PARSE};

/// Select the presentation of findings on the diagnostic stream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Diagnostics {
    /// Render only syntax failures; formatting differences go to stdout.
    Diff,
    /// Compiler-style source snippets and annotations.
    Human,
    /// One location per line.
    Short,
}

#[derive(Debug, Serialize)]
pub(crate) struct Edit {
    pub(crate) end: usize,
    pub(crate) path: String,
    pub(crate) replacement: String,
    pub(crate) start: usize,
}

#[derive(Debug, Serialize)]
struct Finding {
    column: usize,
    confidence: &'static str,
    correction: &'static str,
    end: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<&'static str>,
    id: &'static str,
    line: usize,
    message: String,
    path: String,
    severity: Severity,
    #[serde(skip)]
    snippet: String,
    #[serde(skip)]
    snippet_offset: usize,
    start: usize,
}

impl Finding {
    fn render(&self, out: &mut impl io::Write, renderer: &Renderer, short: bool) -> io::Result<()> {
        let (level, name) = match self.severity {
            Severity::Error => (Level::ERROR, "error"),
            Severity::Warning => (Level::WARNING, "warning"),
        };
        let start = (self.start - self.snippet_offset).min(self.snippet.len());
        let end = (self.end - self.snippet_offset).min(self.snippet.len());
        let snippet = Snippet::source(self.snippet.as_str())
            .line_start(self.line)
            .path(self.path.as_str())
            .annotation(AnnotationKind::Primary.span(start..end));
        let title = match (short, self.help) {
            (true, Some(help)) => borrow::Cow::Owned(format!("{} {help}", self.message)),
            _ => borrow::Cow::Borrowed(self.message.as_str()),
        };
        let mut group = level
            .primary_title(title)
            .element(snippet)
            .element(Level::NOTE.message(format!("`{}` is set to `{name}`", self.id)));

        if let Some(help) = self.help.filter(|_| !short) {
            group = group.element(Level::HELP.message(help));
        }

        writeln!(out, "{}{}", renderer.render(&[group]), if short { "" } else { "\n" })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Gap {
    pub(crate) allowed: bool,
    pub(crate) end: usize,
    pub(crate) separate: bool,
}

#[derive(Debug, Serialize)]
struct Hunk {
    line: usize,
    lines: Vec<String>,
    path: String,
}

/// Complete report, including operational failures, in rendering order.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    applied: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    diffs: Vec<Hunk>,
    edits: Vec<Edit>,
    errors: Vec<String>,
    /// Zero for clean, one for violations, two for operational failure.
    pub exit_code: u8,
    findings: Vec<Finding>,
    #[serde(skip)]
    fragments: collections::BTreeSet<String>,
    limitations: Vec<String>,
    version: u8,
    /// Work performed during initial Rust analysis, excluded from diagnostic JSON.
    #[serde(skip)]
    pub work: Work,
}

impl Report {
    /// Record a failure that prevents analysis from starting or completing.
    #[must_use]
    pub fn failure(error: String) -> Self {
        Self { errors: vec![error], exit_code: 2, version: 1, ..Self::default() }
    }

    pub(crate) fn merge(reports: Vec<Self>, deny_warnings: bool) -> Self {
        let mut result = Self { version: 1, ..Self::default() };

        for report in reports {
            result.applied.extend(report.applied);
            result.edits.extend(report.edits);
            result.work.bytes += report.work.bytes;
            result.work.reads += report.work.reads;
            result.work.parses += report.work.parses;
            result.findings.extend(report.findings);
            result.fragments.extend(report.fragments);
            result.diffs.extend(report.diffs);
            result.errors.extend(report.errors);
            result.limitations.extend(report.limitations);
        }

        result.findings.retain(|finding| {
            finding.id != rules::DOCS || !result.fragments.contains(&finding.path)
        });
        result.findings.sort_unstable_by(|a, b| {
            (&a.path, a.start, a.end, a.id, &a.message)
                .cmp(&(&b.path, b.start, b.end, b.id, &b.message))
        });
        result.exit_code = if result.errors.is_empty() {
            u8::from(result.findings.iter().any(|f| deny_warnings || f.severity == Severity::Error))
        } else {
            2
        };

        result
    }

    pub(crate) fn applied(&mut self, path: String, original: &Self) {
        self.applied.push(path);
        self.work = original.work;
    }

    pub(crate) fn blocked(&self) -> bool {
        !self.errors.is_empty() || self.findings.iter().any(|f| f.id == PARSE)
    }

    /// Render compiler-style diagnostics to stderr, leaving format differences to stdout.
    ///
    /// # Errors
    /// Reports output stream failures.
    pub fn diagnostics(
        &self,
        out: &mut impl io::Write,
        mode: Diagnostics,
        color: bool,
    ) -> io::Result<()> {
        let short = mode == Diagnostics::Short;
        let renderer =
            if color { Renderer::styled().note(DEFAULT_EMPHASIS_STYLE) } else { Renderer::plain() }
                .short_message(short);
        let mut errors = 0;
        let mut warnings = 0;

        for finding in &self.findings {
            if mode == Diagnostics::Diff && finding.id != PARSE {
                continue;
            }

            match finding.severity {
                Severity::Error => errors += 1,
                Severity::Warning => warnings += 1,
            }

            finding.render(out, &renderer, short)?;
        }

        if mode != Diagnostics::Diff {
            for limitation in &self.limitations {
                let note = Level::NOTE.primary_title(limitation.as_str());

                writeln!(out, "{}", renderer.render(&[Group::with_title(note)]))?;
            }
        }

        for error in &self.errors {
            writeln!(
                out,
                "{}",
                renderer.render(&[Group::with_title(Level::ERROR.primary_title(error.as_str()))])
            )?;
        }

        if errors + warnings == 0 {
            return Ok(());
        }

        let plural = |n| if n == 1 { "" } else { "s" };
        let warning = format!("{warnings} warning{} emitted", plural(warnings));
        let title = if errors == 0 {
            Level::WARNING.primary_title(warning)
        } else {
            let suffix = if warnings == 0 { String::new() } else { format!("; {warning}") };

            Level::ERROR.primary_title(format!(
                "aborting due to {errors} previous error{}{suffix}",
                plural(errors)
            ))
        };

        writeln!(
            out,
            "{}{}",
            renderer.render(&[Group::with_title(title)]),
            if short { "" } else { "\n" }
        )
    }

    /// Render three lines of context around each difference, as in rustfmt check mode.
    ///
    /// # Errors
    /// Reports output stream failures.
    pub fn diffs(
        &self,
        out: &mut impl io::Write,
        root: &path::Path,
        color: bool,
    ) -> io::Result<()> {
        for hunk in &self.diffs {
            writeln!(out, "Diff in {}:{}:", root.join(&hunk.path).display(), hunk.line)?;

            for line in &hunk.lines {
                match (color, line.as_bytes().first()) {
                    (true, Some(b'-')) => write!(out, "\x1b[31m{line}\n\x1b(B\x1b[m")?,
                    (true, Some(b'+')) => write!(out, "\x1b[32m{line}\n\x1b(B\x1b[m")?,
                    _ => writeln!(out, "{line}")?,
                }
            }
        }

        Ok(())
    }

    pub(crate) fn validated(&mut self, edits: Vec<Edit>) {
        for finding in &mut self.findings {
            if edits.binary_search_by_key(&finding.start, |e| e.end).is_ok() {
                finding.correction = "automatic";
            }
        }

        self.edits = edits;
    }
}

pub(crate) struct Source<'input> {
    pub(crate) config: &'input Config,
    pub(crate) conflict: bool,
    pub(crate) gaps: collections::BTreeMap<usize, Gap>,
    lines: Vec<usize>,
    pub(crate) path: &'input str,
    pub(crate) report: Report,
    pub(crate) text: &'input str,
}

impl<'input> Source<'input> {
    pub(crate) fn new(path: &'input str, text: &'input str, config: &'input Config) -> Self {
        let mut lines = vec![0];

        lines.extend(text.match_indices('\n').map(|(at, _)| at + 1));

        Self {
            config,
            conflict: false,
            gaps: collections::BTreeMap::new(),
            lines,
            path,
            report: Report::default(),
            text,
        }
    }

    fn build_diff(&mut self) {
        // rustfmt counts the empty line after a terminal newline as context. Give the
        // line tokenizer a terminator for that final, otherwise invisible, context line.
        let original = format!("{}\n", self.text);
        let mut expected = self.expected();

        expected.push('\n');

        let diff = TextDiff::from_lines(original.as_str(), expected.as_str());

        for group in diff.grouped_ops(3) {
            let line = group[0].old_range().start + 1;
            let lines = group
                .iter()
                .flat_map(|op| diff.iter_changes(op))
                .map(|change| {
                    format!("{}{}", change.tag(), change.value().trim_end_matches(['\r', '\n']))
                })
                .collect();

            self.report.diffs.push(Hunk { path: self.path.to_owned(), line, lines });
        }
    }

    pub(crate) fn emit(&mut self, id: &'static str, range: ops::Range<usize>, message: String) {
        let rule = self.config.get(id);

        if !rule.enabled {
            return;
        }

        let line = self.lines.partition_point(|offset| *offset <= range.start);
        let column = self.text[self.lines[line - 1]..range.start].chars().count() + 1;
        let snippet_offset = self.lines[line - 1];
        let line_end = self.lines.get(line).copied().unwrap_or(self.text.len());
        let snippet = self.text[snippet_offset..line_end].trim_end_matches(['\r', '\n']).to_owned();

        self.report.findings.push(Finding {
            column,
            confidence: if id == "fixtures.ambiguous_call" { "uncertain" } else { "confirmed" },
            correction: "manual",
            help: rules::help(id),
            end: range.end,
            id,
            line,
            message,
            path: self.path.to_owned(),
            severity: rule.severity,
            snippet,
            snippet_offset,
            start: range.start,
        });
    }

    // These are visual comparisons only: they must never become entries in `edits`.
    fn expected(&self) -> String {
        let mut text = String::with_capacity(self.text.len());
        let mut from = 0;

        for (&start, &Gap { end, separate, .. }) in &self.gaps {
            text.push_str(&self.text[from..start]);

            let whitespace = &self.text[start..end];
            let newline = if whitespace.contains("\r\n") { "\r\n" } else { "\n" };

            text.push_str(newline);

            if separate {
                text.push_str(newline);
            }

            if let Some((_, indent)) = whitespace.rsplit_once('\n') {
                text.push_str(indent);
            } else {
                let previous = self.text[..start].rsplit('\n').next().unwrap_or_default();

                text.push_str(&previous[..previous.len() - previous.trim_start().len()]);
            }

            from = end;
        }

        text.push_str(&self.text[from..]);

        text
    }

    pub(crate) fn finish(mut self, preview: bool) -> Report {
        if preview && !self.conflict && !self.gaps.is_empty() {
            self.build_diff();
        }

        self.report
    }

    pub(crate) fn flag(&mut self, id: &'static str, node: &ra_ap_syntax::SyntaxNode) {
        let range = node.text_range();
        let offset = if self.text.starts_with('\u{feff}') { 3 } else { 0 };

        self.emit(
            id,
            offset + usize::from(range.start())..offset + usize::from(range.end()),
            rules::message(id).into(),
        );
    }

    pub(crate) fn fragment(&mut self, path: String) {
        self.report.fragments.insert(path);
    }

    pub(crate) fn limitation(&mut self, reason: &str) {
        self.report.limitations.push(format!("{}: {reason}", self.path));
    }

    pub(crate) fn propose(&mut self, range: ops::Range<usize>, separate: bool, id: &str) {
        let allowed = self.config.get(id).fix;
        let start = range.start;
        let end = range.end;

        if let Some(previous) = self.gaps.get_mut(&start) {
            self.conflict |= previous.end != end || previous.separate != separate;
            previous.allowed &= allowed;

            return;
        }

        if self.text.get(range).is_none()
            || self.gaps.range(..start).next_back().is_some_and(|(_, prev)| prev.end > start)
            || self.gaps.range(start..).next().is_some_and(|(&next, _)| next < end)
        {
            self.conflict = true;

            return;
        }

        self.gaps.insert(start, Gap { allowed, end, separate });
    }
}

/// Initial selected Rust inputs only; excludes manifest and context-only reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct Work {
    /// Total size of successfully read Rust inputs in bytes.
    pub bytes: usize,
    /// Number of unique Rust files selected by discovery.
    pub files: usize,
    /// Number of cross-file indexes built for this request.
    pub indexes: usize,
    /// Number of selected-source parser invocations.
    pub parses: usize,
    /// Number of attempted selected-source reads, including failures.
    pub reads: usize,
}
