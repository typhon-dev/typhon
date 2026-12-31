//! # Lexer module for the Typhon programming language.
//!
//! This module is responsible for converting source code into tokens.
//! It uses the `logos` crate for efficient tokenization and adds support for
//! Python-style indentation-based syntax.
//!
//! The lexer handles:
//! - Indentation tracking to generate INDENT/DEDENT tokens
//! - Line continuation handling with backslashes and inside brackets
//! - Implicit string concatenation
//! - Error reporting and recovery
//! - Tab vs. spaces warnings

use std::{collections, mem};

use logos::Lexer as LogosLexer;
use typhon_source::types::{FileId, Position, SourceSpan, Span};

use crate::error::{LexError, LexWarning};
use crate::rules;
use crate::token::{Token, TokenKind};

/// Custom lexer that handles Python's indentation rules.
///
/// Diagnostics produced during tokenization are accumulated locally on the
/// lexer (see [`Lexer::take_errors`] and [`Lexer::take_warnings`]) and drained
/// by the consumer (typically the parser) between tokens. This keeps the lexer
/// free of any dependency on the diagnostics module so it can be extracted
/// into its own crate without inducing a dependency cycle.
#[derive(Debug)]
pub struct Lexer<'src> {
    /// Parallel levels with tabs counted as one byte to detect ambiguous indentation.
    alternate_indents: Vec<usize>,
    /// Whether currently at the beginning of the line
    at_line_start: bool,
    /// Current byte offset
    byte_offset: usize,
    /// Current column
    column: usize,
    /// Errors accumulated during tokenization, drained by the consumer.
    errors: Vec<LexError>,
    /// File identifier
    file_id: FileId,
    /// Whether currently in the context of a bracket expression
    in_brackets: usize,
    /// Indentation management
    indent_stack: Vec<usize>,
    /// The inner logos lexer
    inner: LogosLexer<'src, TokenKind>,
    /// Current line
    line: usize,
    /// Queue of pending tokens to return
    pending_tokens: collections::VecDeque<Token<'src>>,
    /// Track the previous token for implicit string concatenation
    prev_token: Option<Token<'src>>,
    /// Source code
    source: &'src str,
    /// Warnings accumulated during tokenization, drained by the consumer.
    warnings: Vec<LexWarning>,
}

impl<'src> Lexer<'src> {
    /// Create a new lexer for the given source.
    ///
    /// The lexer accumulates diagnostics internally; consumers should drain
    /// them via [`Lexer::take_errors`] and [`Lexer::take_warnings`] between
    /// tokens (or at end of stream) and forward them to their preferred
    /// reporting sink. Conversion to the parser's `Diagnostic` type is
    /// available via the `From` impls in the parser's diagnostics module.
    #[must_use]
    pub fn new(source: &'src str, file_id: FileId) -> Self {
        let inner = LogosLexer::new(source);

        Self {
            alternate_indents: vec![0],
            at_line_start: true,
            byte_offset: 0,
            column: 1,
            errors: vec![],
            file_id,
            in_brackets: 0,
            indent_stack: vec![0], // Start with no indentation
            inner,
            line: 1,
            pending_tokens: collections::VecDeque::new(),
            prev_token: None,
            source,
            warnings: vec![],
        }
    }

    /// Returns the current byte offset, including the full invalid token after a lexical failure.
    #[must_use]
    pub const fn byte_offset(&self) -> usize {
        self.byte_offset
    }

    /// Returns the one-based byte column, independent of visual tab stops.
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }

    /// Returns the file ID.
    #[must_use]
    pub const fn file_id(&self) -> FileId {
        self.file_id
    }

    /// Handles indentation when the lexer is at the start of a logical line.
    fn handle_line_start_indentation(&mut self) -> Option<Token<'src>> {
        self.at_line_start = false;

        let start = Position::new(self.line, 1, self.byte_offset);
        let line = &self.source[self.byte_offset..];
        let (bytes, width, alternate, mixed) = rules::scan_indentation(line);
        let content = &line[bytes..];

        if matches!(content.as_bytes().first(), None | Some(b'\n' | b'\r' | b'#')) {
            return None;
        }

        let end = Position::new(self.line, 1 + bytes, self.byte_offset + bytes);
        let prefix = SourceSpan::new(start, end, self.file_id);
        let current = *self.indent_stack.last().unwrap();
        let increasing = width > current;

        while self.indent_stack.last().is_some_and(|&level| level > width) {
            let _ = self.indent_stack.pop();
            let _ = self.alternate_indents.pop();

            self.pending_tokens
                .push_back(Token::with_empty_lexeme(TokenKind::Dedent, start.offset..start.offset));
        }

        let expected = *self.indent_stack.last().unwrap();
        let previous = *self.alternate_indents.last().unwrap();

        if !increasing && width != expected {
            self.errors.push(LexError::invalid_syntax(
                format!("Inconsistent indentation: dedent to column {width} does not match any outer level"),
                prefix,
            ));
        } else if width.cmp(&expected) != alternate.cmp(&previous) {
            self.errors.push(LexError::invalid_syntax(
                "Ambiguous indentation: inconsistent use of tabs and spaces",
                prefix,
            ));
        } else if mixed {
            self.warnings.push(LexWarning::message("Indentation: mixing tabs and spaces", prefix));
        }

        if increasing {
            self.indent_stack.push(width);
            self.alternate_indents.push(alternate);
            self.pending_tokens
                .push_back(Token::with_empty_lexeme(TokenKind::Indent, start.offset..start.offset));
        }

        let token = self.pending_tokens.pop_front()?;

        self.prev_token = Some(token.clone());

        Some(token)
    }

    /// Returns the number of open brackets
    #[must_use]
    pub const fn in_brackets(&self) -> usize {
        self.in_brackets
    }

    /// Returns the current indentation stack
    #[must_use]
    pub fn indent_stack(&self) -> &[usize] {
        &self.indent_stack
    }

    /// Returns whether the lexer is currently at the start of a line
    #[must_use]
    pub const fn is_at_line_start(&self) -> bool {
        self.at_line_start
    }

    /// Returns the current line number
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// Get the next token from the logos lexer
    fn next_logos_token(&mut self) -> Option<Token<'src>> {
        let Some(kind) = self.inner.next() else {
            self.column += self.source.len() - self.byte_offset;
            self.byte_offset = self.source.len();

            if self.indent_stack.len() <= 1 {
                return None;
            }

            // End of file - generate necessary DEDENT tokens
            let _ = self.indent_stack.pop();
            let _ = self.alternate_indents.pop();
            let pos = Position::new(self.line, self.column, self.byte_offset);
            let source_span = SourceSpan::new(pos, pos, self.file_id);
            let span: Span = source_span.into();
            let token = Token::with_empty_lexeme(TokenKind::Dedent, span.into());

            return Some(token);
        };
        let token_span = self.inner.span();
        let start_offset = token_span.start;
        let end_offset = token_span.end;

        // Update position info
        let start_line = self.line;

        // Logos skips horizontal whitespace and comments. Source columns count bytes.
        self.column += start_offset - self.byte_offset;
        self.byte_offset = end_offset;

        let start_col = self.column;
        let lexeme = &self.source[start_offset..end_offset];

        // Update line/column information for the current token
        for (index, byte) in lexeme.bytes().enumerate() {
            if byte == b'\n' || (byte == b'\r' && lexeme.as_bytes().get(index + 1) != Some(&b'\n'))
            {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }

        // Create span for the token
        let start_pos = Position::new(start_line, start_col, start_offset);
        let end_pos = Position::new(self.line, self.column, end_offset);
        let source_span = SourceSpan::new(start_pos, end_pos, self.file_id);
        let span: Span = source_span.into();
        let Ok(token_kind) = kind else {
            // Record an `InvalidToken` error and return `None` so the
            // outer iterator can decide whether to continue.
            self.errors.push(LexError::InvalidToken {
                character: self.source[start_offset..end_offset].chars().next().unwrap_or('?'),
                line: start_line,
                column: start_col,
            });

            return None;
        };

        // Check if this identifier is actually a soft keyword
        let token_kind = if token_kind == TokenKind::Identifier {
            rules::check_soft_keyword(lexeme).unwrap_or(token_kind)
        } else {
            token_kind
        };
        let token = Token::new(token_kind, lexeme, span.into());

        Some(token)
    }

    /// Returns the current source code being lexed.
    #[must_use]
    pub const fn source(&self) -> &'src str {
        self.source
    }

    /// Drain accumulated lexer errors.
    ///
    /// Consumers (typically a parser) should call this after
    /// each token (or at end of stream) and forward the returned errors via
    /// `Diagnostic::from(LexError)` to their reporting sink.
    pub fn take_errors(&mut self) -> Vec<LexError> {
        mem::take(&mut self.errors)
    }

    /// Drain accumulated lexer warnings.
    ///
    /// Consumers should call this alongside [`Lexer::take_errors`] and
    /// forward the returned warnings via `Diagnostic::from(LexWarning)`.
    pub fn take_warnings(&mut self) -> Vec<LexWarning> {
        mem::take(&mut self.warnings)
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        // Return pending tokens first
        if let Some(token) = self.pending_tokens.pop_front() {
            self.prev_token = Some(token.clone());

            return Some(token);
        }

        // Handle indentation at line start
        if self.at_line_start
            && self.in_brackets == 0
            && let Some(token) = self.handle_line_start_indentation()
        {
            return Some(token);
        }

        // Get the next token from the logos lexer
        let token_result = self.next_logos_token();
        let token = token_result.as_ref()?;

        // Handle brackets (for tracking implicit line continuation)
        match token.kind {
            TokenKind::LeftParen | TokenKind::LeftBracket | TokenKind::LeftBrace => {
                self.in_brackets += 1;
            }
            TokenKind::RightParen | TokenKind::RightBracket | TokenKind::RightBrace
                if self.in_brackets > 0 =>
            {
                self.in_brackets -= 1;
            }
            // Skip newlines inside brackets (implicit line continuation)
            TokenKind::Newline if self.in_brackets > 0 => return self.next(),
            TokenKind::Newline => {
                self.at_line_start = true;
            }
            _ => {}
        }

        // Handle implicit string concatenation
        if let Some(prev) = &self.prev_token
            && rules::is_string_literal(prev.kind)
            && rules::is_string_literal(token.kind)
        {
            // Combine the two string literals and adjust span
            let combined_token = rules::join_string_literals(prev, token, self.source);

            self.prev_token = Some(combined_token.clone());

            return Some(combined_token);
        }

        self.prev_token = token_result.clone();

        token_result
    }
}
