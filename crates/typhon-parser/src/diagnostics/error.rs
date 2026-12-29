//! Error types for the Typhon parser.
//!
//! This module defines the error types used by the Typhon parser, including:
//! - `DiagnosticLevel`: Severity level of diagnostic messages
//! - `ParseError`: Errors that can occur during parsing
//! - `Diagnostic`: A diagnostic message with source location
//!
//! Lexer-specific error and warning types live in the [`typhon_lexer`] crate
//! and are bridged into [`Diagnostic`] via `From` impls below; this directionality
//! (consumer depends on producer) keeps the lexer free of any dependency on
//! the diagnostics module.

use std::{fmt, io};

use thiserror::Error;
use typhon_lexer::error::{LexError, LexWarning};
use typhon_lexer::token::{Token, TokenKind};
use typhon_source::types::SourceSpan;
/// Represents the severity level of a diagnostic message.
///
/// Used to categorize diagnostic messages by their severity, allowing
/// the compiler to present them appropriately to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticLevel {
    /// An error that prevents successful compilation
    Error,
    /// Informational message
    Info,
    /// Additional notes about other diagnostics
    Note,
    /// A warning about potential issues
    Warning,
}

impl DiagnosticLevel {
    /// Returns a string representation of the diagnostic level
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Info => "info",
            Self::Note => "note",
            Self::Warning => "warning",
        }
    }

    /// Returns the ANSI color code for the level
    #[must_use]
    pub const fn color_code(&self) -> &'static str {
        match self {
            Self::Error => "\x1b[31m",   // Red
            Self::Info => "\x1b[36m",    // Cyan
            Self::Note => "\x1b[34m",    // Blue
            Self::Warning => "\x1b[33m", // Yellow
        }
    }

    /// Returns the ANSI reset code
    #[must_use]
    pub const fn reset_code() -> &'static str {
        "\x1b[0m"
    }
}

impl fmt::Display for DiagnosticLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.as_str())
    }
}

/// Parser error type
#[derive(Clone, Debug, Error)]
pub enum ParseError {
    /// Indentation error
    #[error("Indentation error: {message}")]
    IndentationError {
        /// Error message
        message: String,
        /// Span of the error
        span: SourceSpan,
    },
    /// Invalid literal value
    #[error("Invalid literal: {message}")]
    InvalidLiteral {
        /// Description of the literal error
        message: String,
        /// Location of the error
        span: SourceSpan,
    },
    /// Invalid syntax
    #[error("Invalid syntax: {message}")]
    InvalidSyntax {
        /// Error message
        message: String,
        /// Span of the error
        span: SourceSpan,
    },
    /// Error during lexical analysis
    #[error("Lexical error: {message}")]
    LexicalError {
        /// Description of the lexical error
        message: String,
        /// Location of the error
        span: SourceSpan,
    },
    /// Other error
    #[error("{0}")]
    Other(String),
    /// Unexpected end of file
    #[error("Unexpected end of file at {span}")]
    UnexpectedEof {
        /// Expected token kinds
        expected: Vec<TokenKind>,
        /// Span of the error
        span: SourceSpan,
    },
    /// Unexpected token encountered
    #[error("Unexpected token '{token_kind}' at {}:{} (expected one of: {:?})", .span.start.line, .span.start.column, .expected)]
    UnexpectedToken {
        /// Expected token kinds
        expected: Vec<TokenKind>,
        /// Span of the error
        span: SourceSpan,
        /// Token kind for display purposes
        token_kind: String,
    },
}

/// Helper functions for creating parse errors
impl ParseError {
    /// Creates a new indentation error.
    pub fn indentation_error(message: impl Into<String>, span: SourceSpan) -> Self {
        Self::IndentationError { message: message.into(), span }
    }

    /// Creates a new invalid literal error.
    pub fn invalid_literal(message: impl Into<String>, span: SourceSpan) -> Self {
        Self::InvalidLiteral { message: message.into(), span }
    }

    /// Creates a new invalid syntax error.
    pub fn invalid_syntax(message: impl Into<String>, span: SourceSpan) -> Self {
        Self::InvalidSyntax { message: message.into(), span }
    }

    /// Creates a new lexical error.
    pub fn lexical_error(message: impl Into<String>, span: SourceSpan) -> Self {
        Self::LexicalError { message: message.into(), span }
    }

    /// Creates a new other error.
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other(message.into())
    }

    /// Creates a new unexpected EOF error.
    #[must_use]
    pub const fn unexpected_eof(expected: Vec<TokenKind>, span: SourceSpan) -> Self {
        Self::UnexpectedEof { expected, span }
    }

    /// Creates a new unexpected token error.
    #[must_use]
    pub fn unexpected_token(
        token_kind: TokenKind,
        expected: Vec<TokenKind>,
        span: SourceSpan,
    ) -> Self {
        let token_kind = format!("{token_kind}");

        Self::UnexpectedToken { expected, span, token_kind }
    }
}

impl From<io::Error> for ParseError {
    fn from(err: io::Error) -> Self {
        Self::Other(err.to_string())
    }
}

/// A diagnostic message with source location information.
///
/// Diagnostics represent issues found during parsing, type checking, or other
/// compiler stages. They include severity level, message, source location,
/// and optional notes and suggestions.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    /// Optional error code (like E0001)
    pub code: Option<String>,
    /// The severity level of this diagnostic
    pub level: DiagnosticLevel,
    /// The message describing the issue
    pub message: String,
    /// Additional explanatory notes
    pub notes: Vec<String>,
    /// Source location of the issue
    pub span: SourceSpan,
    /// Suggested fixes or alternatives
    pub suggestions: Vec<String>,
}

impl Diagnostic {
    /// Create a new error diagnostic
    #[must_use]
    pub const fn error(message: String, span: SourceSpan) -> Self {
        Self {
            code: None,
            level: DiagnosticLevel::Error,
            message,
            notes: vec![],
            span,
            suggestions: vec![],
        }
    }

    /// Create a new info diagnostic
    #[must_use]
    pub const fn info(message: String, span: SourceSpan) -> Self {
        Self {
            code: None,
            level: DiagnosticLevel::Info,
            message,
            notes: vec![],
            span,
            suggestions: vec![],
        }
    }

    /// Create a new note diagnostic
    #[must_use]
    pub const fn note(message: String, span: SourceSpan) -> Self {
        Self {
            code: None,
            level: DiagnosticLevel::Note,
            message,
            notes: vec![],
            span,
            suggestions: vec![],
        }
    }

    /// Create a new warning diagnostic
    #[must_use]
    pub const fn warning(message: String, span: SourceSpan) -> Self {
        Self {
            code: None,
            level: DiagnosticLevel::Warning,
            message,
            notes: vec![],
            span,
            suggestions: vec![],
        }
    }

    /// Add an error code to this diagnostic
    #[must_use]
    pub fn with_code(mut self, code: String) -> Self {
        self.code = Some(code);

        self
    }

    /// Add an explanatory note to this diagnostic
    #[must_use]
    pub fn with_note(mut self, note: String) -> Self {
        self.notes.push(note);

        self
    }

    /// Add multiple explanatory notes to this diagnostic
    #[must_use]
    pub fn with_notes(mut self, notes: Vec<String>) -> Self {
        self.notes.extend(notes);

        self
    }

    /// Add a suggested fix to this diagnostic
    #[must_use]
    pub fn with_suggestion(mut self, suggestion: String) -> Self {
        self.suggestions.push(suggestion);

        self
    }

    /// Add multiple suggested fixes to this diagnostic
    #[must_use]
    pub fn with_suggestions(mut self, suggestions: Vec<String>) -> Self {
        self.suggestions.extend(suggestions);

        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let color = self.level.color_code();
        let reset = DiagnosticLevel::reset_code();

        write!(formatter, "{}{}{}: {}", color, self.level, reset, self.message)?;

        if let Some(code) = &self.code {
            write!(formatter, " [{code}]")?;
        }

        write!(formatter, " at {}", self.span)?;

        for note in &self.notes {
            write!(formatter, "\n  note: {note}")?;
        }

        for suggestion in &self.suggestions {
            write!(formatter, "\n  suggestion: {suggestion}")?;
        }

        Ok(())
    }
}

/// Convert [`LexError`] into a [`Diagnostic`].
///
/// This is the consumer-side bridge that lets the parser forward lexer errors
/// drained from [`Lexer::take_errors`](typhon_lexer::lexer::Lexer::take_errors) into
/// the diagnostic reporter without the lexer ever depending on diagnostics.
impl From<LexError> for Diagnostic {
    fn from(error: LexError) -> Self {
        match error {
            LexError::IndentationError { message, .. } => {
                let span = SourceSpan::default();

                Self::error(message, span)
                    .with_note("Python-style indentation is significant in Typhon".to_string())
            }
            LexError::InvalidCharacter { character, .. } => {
                let span = SourceSpan::default(); // TODO: derive span from line/column.

                Self::error(format!("Invalid character: '{character}'"), span)
            }
            LexError::InvalidIndentation { expected, found, .. } => {
                let span = SourceSpan::default(); // TODO: derive span from line/column.

                Self::error(
                    format!("Invalid indentation: expected {expected}, found {found}"),
                    span,
                )
                .with_note("Python-style indentation is significant in Typhon".to_string())
            }
            LexError::InvalidSyntax { message, span } => {
                Self::error(format!("Invalid syntax: {message}"), span)
            }
            LexError::InvalidToken { character, .. } => {
                let span = SourceSpan::default(); // TODO: derive span from line/column.

                Self::error(format!("Invalid token: '{character}'"), span)
            }
            LexError::Other(message) => Self::error(message, SourceSpan::default()),
            LexError::UnexpectedEof => {
                Self::error("Unexpected end of file".to_string(), SourceSpan::default())
            }
        }
    }
}

/// Convert [`LexWarning`] into a [`Diagnostic`].
///
/// This is the consumer-side bridge for warnings drained from
/// [`Lexer::take_warnings`](typhon_lexer::lexer::Lexer::take_warnings).
impl From<LexWarning> for Diagnostic {
    fn from(warning: LexWarning) -> Self {
        match warning {
            LexWarning::Message { message, span } => Self::warning(message, span),
        }
    }
}

/// Convert `ParserError` to Diagnostic
impl From<ParseError> for Diagnostic {
    fn from(error: ParseError) -> Self {
        match error {
            ParseError::UnexpectedToken { expected, span, token_kind, .. } => {
                let expected_str = if expected.is_empty() {
                    "something else".to_string()
                } else {
                    expected.iter().map(|kind| format!("{kind}")).collect::<Vec<_>>().join(", ")
                };

                Self::error(format!("Unexpected token {token_kind}, expected {expected_str}"), span)
                    .with_suggestion(format!("Try using one of: {expected_str}"))
            }
            ParseError::UnexpectedEof { expected, span } => {
                let expected_str = if expected.is_empty() {
                    "more input".to_string()
                } else {
                    expected.iter().map(|kind| format!("{kind}")).collect::<Vec<_>>().join(", ")
                };

                Self::error(format!("Unexpected end of file, expected {expected_str}"), span)
            }
            ParseError::InvalidSyntax { message, span } => {
                Self::error(format!("Invalid syntax: {message}"), span)
            }
            ParseError::IndentationError { message, span } => {
                Self::error(format!("Indentation error: {message}"), span)
                    .with_note("Python-style indentation is significant in Typhon".to_string())
            }
            ParseError::LexicalError { message, span } => {
                Self::error(format!("Lexical error: {message}"), span)
            }
            ParseError::InvalidLiteral { message, span } => {
                Self::error(format!("Invalid literal: {message}"), span)
            }
            ParseError::Other(message) => Self::error(message, SourceSpan::default()),
        }
    }
}

/// Builder for parser errors
#[derive(Clone, Debug)]
pub struct ParseErrorBuilder {
    /// Column number
    column: Option<usize>,
    /// Expected token kinds
    expected: Vec<TokenKind>,
    /// Line number
    line: Option<usize>,
    /// Error message
    message: Option<String>,
    /// Span of the error
    span: Option<SourceSpan>,
    /// Token that was encountered
    token: Option<Token<'static>>,
}

impl ParseErrorBuilder {
    /// Creates a new parse error builder.
    #[must_use]
    pub const fn new() -> Self {
        Self { column: None, expected: vec![], line: None, message: None, span: None, token: None }
    }

    /// Builds the parse error.
    #[must_use]
    pub fn build(self) -> ParseError {
        if let Some(token) = self.token {
            if let Some(span) = self.span {
                let token_kind = format!("{}", token.kind);

                ParseError::UnexpectedToken { expected: self.expected, span, token_kind }
            } else {
                // Fall back to Other if we don't have a span
                ParseError::Other(format!("Unexpected token: {}", token.kind))
            }
        } else if let Some(message) = self.message {
            if let Some(span) = self.span {
                ParseError::InvalidSyntax { message, span }
            } else {
                ParseError::Other(message)
            }
        } else if let Some(span) = self.span {
            ParseError::UnexpectedEof { expected: self.expected, span }
        } else {
            ParseError::Other("Unknown parser error".to_string())
        }
    }

    /// Sets the column number.
    #[must_use]
    pub const fn column(mut self, column: usize) -> Self {
        self.column = Some(column);

        self
    }

    /// Adds an expected token kind.
    #[must_use]
    pub fn expected(mut self, kind: TokenKind) -> Self {
        self.expected.push(kind);

        self
    }

    /// Adds multiple expected token kinds.
    #[must_use]
    pub fn expected_kinds(mut self, kinds: Vec<TokenKind>) -> Self {
        self.expected.extend(kinds);

        self
    }

    /// Sets the line number.
    #[must_use]
    pub const fn line(mut self, line: usize) -> Self {
        self.line = Some(line);

        self
    }

    /// Sets the error message.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());

        self
    }

    /// Sets the span of the error.
    #[must_use]
    pub const fn span(mut self, span: SourceSpan) -> Self {
        self.span = Some(span);

        self
    }

    /// Sets the token that was encountered.
    #[must_use]
    pub const fn token(mut self, token: Token<'static>) -> Self {
        // Create a new static token with owned string
        let token_static: Token<'static> = token;

        self.token = Some(token_static);

        self
    }
}

impl Default for ParseErrorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Result type for parser operations
pub type ParseResult<T> = Result<T, ParseError>;
