//! Utility functions and helpers used across the Typhon parser.
//!
//! This module provides utility functions, helper macros, and testing utilities
//! that are used throughout the Typhon parser implementation.

use typhon_lexer::token::TokenKind;
use typhon_source::types::{SourceSpan, Span};
/// The size of a tab character in spaces.
pub const TAB_SIZE: usize = 4;

/// Calculates the number of spaces or equivalent tab spaces at a given position.
///
/// Tabs are counted as [`TAB_SIZE`] spaces.
#[must_use]
pub fn calculate_indentation(content: &str, start_pos: usize) -> usize {
    let mut count = 0;

    for byte in content.bytes().skip(start_pos) {
        match byte {
            b' ' => count += 1,
            b'\t' => count += TAB_SIZE,
            _ => break,
        }
    }

    count
}

/// Determine if a token can start a statement.
#[must_use]
pub const fn can_start_statement(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Assert
            | TokenKind::Break
            | TokenKind::Class
            | TokenKind::Continue
            | TokenKind::Def
            | TokenKind::For
            | TokenKind::From
            | TokenKind::Identifier
            | TokenKind::If
            | TokenKind::Import
            | TokenKind::Pass
            | TokenKind::Raise
            | TokenKind::Return
            | TokenKind::Try
            | TokenKind::While
            | TokenKind::With
    )
}

/// Create a new `Span` that encompasses multiple `Span`s.
#[must_use]
pub fn combine_simple_spans(spans: &[Span]) -> Option<Span> {
    if spans.is_empty() {
        return None;
    }

    let mut start = spans[0].start;
    let mut end = spans[0].end;

    for span in spans.iter().skip(1) {
        start = start.min(span.start);
        end = end.max(span.end);
    }

    Some(Span { start, end })
}

/// Create a new span that encompasses multiple spans.
///
/// ## Panics
///
/// Panics if any span belongs to a different file than the first span.
#[must_use]
pub fn combine_spans(spans: &[SourceSpan]) -> Option<SourceSpan> {
    if spans.is_empty() {
        return None;
    }

    let first = spans[0];
    let last = spans[spans.len() - 1];

    for span in spans {
        assert!((span.file_id == first.file_id), "Cannot combine spans from different files");
    }

    Some(SourceSpan { start: first.start, end: last.end, file_id: first.file_id })
}

/// Compute line start offsets for a source string.
///
/// Returns a vector of byte offsets where each line begins.
/// The first element is always 0 (first line starts at byte 0).
#[inline]
#[must_use]
pub fn compute_line_starts(source: &str) -> Vec<usize> {
    let mut starts = vec![0];

    for (i, c) in source.char_indices() {
        if c == '\n' {
            starts.push(i + 1);
        }
    }

    starts
}

/// Determines if a character can be part of an identifier.
///
/// In Typhon, identifiers can contain underscores, ASCII letters, and digits
/// (except at the first position).
#[inline]
#[must_use]
pub const fn is_id_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

/// Determines if a character can be the start of an identifier.
///
/// In Typhon, identifiers can start with an underscore or an ASCII letter.
#[inline]
#[must_use]
pub const fn is_id_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}
