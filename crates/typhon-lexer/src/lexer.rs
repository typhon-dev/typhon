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

use std::{cmp, collections, mem};

use logos::Lexer as LogosLexer;
use typhon_source::types::{FileID, Position, SourceSpan, Span};

use crate::error::{LexError, LexWarning};
use crate::rules::{
    check_soft_keyword,
    is_in_template_string_context,
    is_string_literal,
    join_string_literals,
};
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
    /// Whether currently at the beginning of the line
    at_line_start: bool,
    /// Current byte offset
    byte_offset: usize,
    /// Current column
    column: usize,
    /// Errors accumulated during tokenization, drained by the consumer.
    errors: Vec<LexError>,
    /// File identifier
    file_id: FileID,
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
    /// available via the `From` impls in [`crate::diagnostics`].
    #[must_use]
    pub fn new(source: &'src str, file_id: FileID) -> Self {
        let inner = LogosLexer::new(source);

        Self {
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

    /// Handles indentation when the lexer is at the start of a logical line.
    fn handle_line_start_indentation(&mut self) -> Option<Token<'src>> {
        let (space_count, is_blank_or_comment) = self.read_line_indentation();

        if is_blank_or_comment {
            self.at_line_start = false;

            return None;
        }

        let current_indent = *self.indent_stack.last().unwrap();

        match space_count.cmp(&current_indent) {
            cmp::Ordering::Greater => Some(self.create_indent_token(space_count)),
            cmp::Ordering::Less => self.create_dedent_token(space_count),
            cmp::Ordering::Equal => {
                self.at_line_start = false;
                None
            }
        }
    }

    /// Creates an indentation token for an increased indentation level.
    fn create_indent_token(&mut self, space_count: usize) -> Token<'src> {
        self.indent_stack.push(space_count);

        let pos = Position::new(self.line, 1, self.byte_offset - space_count);
        let source_span = SourceSpan::new(pos, pos, self.file_id);
        let span: Span = source_span.into();
        let token = Token::with_empty_lexeme(TokenKind::Indent, span.into());

        self.prev_token = Some(token.clone());
        self.at_line_start = false;

        token
    }

    /// Creates one or more dedentation tokens for decreased indentation.
    fn create_dedent_token(&mut self, space_count: usize) -> Option<Token<'src>> {
        let mut dedent_tokens = vec![];

        while self.indent_stack.last().is_some_and(|&level| space_count < level) {
            let _ = self.indent_stack.pop();

            self.push_inconsistent_indentation_error(space_count);

            let pos = Position::new(self.line, 1, self.byte_offset - space_count);
            let source_span = SourceSpan::new(pos, pos, self.file_id);
            let span: Span = source_span.into();

            dedent_tokens.push(Token::with_empty_lexeme(TokenKind::Dedent, span.into()));
        }

        if dedent_tokens.is_empty() {
            return None;
        }

        dedent_tokens.reverse();
        self.pending_tokens.extend(dedent_tokens);

        let token = self.pending_tokens.pop_front().unwrap();

        self.prev_token = Some(token.clone());
        self.at_line_start = false;

        Some(token)
    }

    /// Pushes an indentation error if the current indentation level is inconsistent.
    fn push_inconsistent_indentation_error(&mut self, space_count: usize) {
        let Some(expected) = self.indent_stack.last().copied() else {
            return;
        };

        if self.indent_stack.contains(&space_count) {
            return;
        }

        self.errors.push(LexError::IndentationError {
            message: "Inconsistent indentation level".to_string(),
            expected,
            found: space_count,
        });
    }

    /// Reads indentation at the start of the current source line.
    fn read_line_indentation(&mut self) -> (usize, bool) {
        let mut space_count = 0;
        let mut chars = self.source[self.byte_offset..].chars();

        for char in chars.by_ref() {
            match char {
                ' ' => {
                    space_count += 1;
                    self.byte_offset += 1;
                    self.column += 1;
                }
                '\t' => {
                    space_count += 8;
                    self.byte_offset += 1;
                    self.column += 1;

                    let pos = Position::new(self.line, self.column, self.byte_offset - 1);
                    let source_span = SourceSpan::new(pos, pos, self.file_id);

                    self.warnings.push(LexWarning::message(
                        "Inconsistent indentation: mixing tabs and spaces",
                        source_span,
                    ));
                }
                _ => break,
            }
        }

        let is_blank_or_comment = matches!(chars.next(), None | Some('\n' | '#'));

        (space_count, is_blank_or_comment)
    }

    /// Get the next token from the logos lexer
    fn next_logos_token(&mut self) -> Option<Token<'src>> {
        let result = self.inner.next();

        if let Some(kind) = result {
            let token_span = self.inner.span();
            let start_offset = token_span.start;
            let end_offset = token_span.end;

            // Update position info
            let start_line = self.line;
            let start_col = self.column;
            let lexeme = &self.source[start_offset..end_offset];

            // Update line/column information for the current token
            for char in lexeme.chars() {
                if char == '\n' {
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

            if let Ok(token_kind) = kind {
                // Check if this is a soft keyword
                let token_kind = if token_kind == TokenKind::Identifier {
                    // Check if this identifier is actually a soft keyword
                    check_soft_keyword(lexeme).unwrap_or(token_kind)
                } else {
                    token_kind
                };

                // Create token
                let token = Token::new(token_kind, lexeme, span.into());

                // Update byte offset
                self.byte_offset = end_offset;

                Some(token)
            } else {
                // Record an `InvalidToken` error and return `None` so the
                // outer iterator can decide whether to continue.
                self.errors.push(LexError::InvalidToken {
                    character: self.source[start_offset..end_offset].chars().next().unwrap_or('?'),
                    line: start_line,
                    column: start_col,
                });

                None
            }
        } else if self.indent_stack.len() > 1 {
            // End of file - generate necessary DEDENT tokens
            let _ = self.indent_stack.pop();
            let pos = Position::new(self.line, self.column, self.byte_offset);
            let source_span = SourceSpan::new(pos, pos, self.file_id);
            let span: Span = source_span.into();
            let token = Token::with_empty_lexeme(TokenKind::Dedent, span.into());

            Some(token)
        } else {
            None
        }
    }

    /// Returns the current source code being lexed.
    #[must_use]
    pub const fn source(&self) -> &'src str {
        self.source
    }

    /// Returns the file ID.
    #[must_use]
    pub const fn file_id(&self) -> FileID {
        self.file_id
    }

    /// Drain accumulated lexer errors.
    ///
    /// Consumers (typically [`crate::parser::Parser`]) should call this after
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

    /// Returns the current line number
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// Returns the current column number
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }

    /// Returns the current byte offset
    #[must_use]
    pub const fn byte_offset(&self) -> usize {
        self.byte_offset
    }

    /// Returns whether the lexer is currently at the start of a line
    #[must_use]
    pub const fn is_at_line_start(&self) -> bool {
        self.at_line_start
    }

    /// Returns the current indentation stack
    #[must_use]
    pub fn indent_stack(&self) -> &[usize] {
        &self.indent_stack
    }

    /// Returns the number of open brackets
    #[must_use]
    pub const fn in_brackets(&self) -> usize {
        self.in_brackets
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

        if let Some(token) = &token_result {
            // Handle brackets (for tracking implicit line continuation)
            match token.kind {
                TokenKind::LeftParen | TokenKind::LeftBracket | TokenKind::LeftBrace => {
                    self.in_brackets += 1;
                }
                TokenKind::RightParen | TokenKind::RightBracket | TokenKind::RightBrace => {
                    if self.in_brackets > 0 {
                        self.in_brackets -= 1;
                    }
                }
                TokenKind::Newline => {
                    // Skip newlines inside brackets (implicit line continuation)
                    if self.in_brackets > 0 {
                        return self.next();
                    }
                    self.at_line_start = true;
                }
                _ => {}
            }

            // Handle specialized contextual lexing for template strings
            if let Some(prev) = &self.prev_token {
                // For template string interpolation: {expr}
                // When we see a left brace inside a template string context,
                // we'll treat it as the start of an interpolation
                if is_in_template_string_context(prev.kind, self.in_brackets)
                    && token.kind == TokenKind::LeftBrace
                {
                    // We're in a template string interpolation context
                    // Continue processing normally, but with awareness of being in interpolation
                    // This will be used by the parser to know when to parse expressions in template
                    // strings
                }

                // For union type operator: Type1 | Type2
                // When we see a pipe in a type annotation context, it should be treated as a union
                // operator The type annotation context is detected by the parser, not here in the
                // lexer
            }

            // Handle implicit string concatenation
            if let Some(prev) = &self.prev_token
                && is_string_literal(prev.kind)
                && is_string_literal(token.kind)
            {
                // Combine the two string literals and adjust span
                let combined_token = join_string_literals(prev, token, self.source);
                self.prev_token = Some(combined_token.clone());

                return Some(combined_token);
            }

            self.prev_token = token_result.clone();
        }

        token_result
    }
}
