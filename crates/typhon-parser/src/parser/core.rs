//! Parser core state, cursor helpers, and typed parse entry point.

use std::{collections, mem, sync};

use typhon_ast::ast::Ast;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::error::LexError;
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::{Token, TokenKind};
use typhon_source::types::{FileId, Position, SourceManager, SourceSpan, Span};

use crate::context::ContextStack;
use crate::diagnostics::{
    Diagnostic,
    DiagnosticReporter,
    ParseError,
    ParseErrorBuilder,
    ParseResult,
};
/// Parses one AST grammar production from a [`Parser`].
///
/// This mirrors `syn::parse::Parse`: each grammar production implements the
/// trait once, and callers use [`Parser::parse`] to request the production by
/// type. Implementations should contain the grammar logic for their production
/// rather than exposing a large public surface of `parse_*` methods.
pub trait Parse {
    /// Parse this production from `parser` and return the allocated AST node ID.
    ///
    /// ## Errors
    ///
    /// Returns a parse error when the token stream does not match this production.
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId>;
}

/// The Parser struct is responsible for converting a stream of tokens
/// into an Abstract Syntax Tree (AST).
///
/// It uses an arena-based memory allocation strategy for efficient storage
/// and traversal of the AST nodes.
#[derive(Debug)]
pub struct Parser<'src> {
    /// AST instance for node allocation
    pub(crate) ast: Ast,
    /// Context stack for tracking parsing context
    pub context_stack: ContextStack,
    /// Current token
    pub(crate) current: Token<'src>,
    /// Diagnostic reporter for error messages
    diagnostics: DiagnosticReporter,
    /// File identifier
    pub(crate) file_id: FileId,
    /// Track indentation for Python-style blocks
    pub(crate) indent_stack: Vec<usize>,
    /// Lexer providing tokens
    lexer: Lexer<'src>,
    /// Additional lookahead buffer for `peek_nth()`
    lookahead_buffer: collections::VecDeque<Token<'src>>,
    /// Lookahead token
    peek: Token<'src>,
    /// Source code being parsed
    pub(crate) source: &'src str,
    /// Source manager for file information
    pub(crate) source_manager: sync::Arc<SourceManager>,
}

impl<'src> Parser<'src> {
    /// Create a new parser for the given source code
    #[must_use]
    pub fn new(
        source: &'src str,
        file_id: FileId,
        source_manager: sync::Arc<SourceManager>,
    ) -> Self {
        Self::with_input(
            source,
            source_manager,
            Lexer::new(source, file_id),
            collections::VecDeque::new(),
        )
    }

    fn with_input(
        source: &'src str,
        source_manager: sync::Arc<SourceManager>,
        lexer: Lexer<'src>,
        lookahead_buffer: collections::VecDeque<Token<'src>>,
    ) -> Self {
        let file_id = lexer.file_id();
        let diagnostics = DiagnosticReporter::new(source_manager.clone());

        // Create default tokens to initialize current and peek
        let default_token = Token::with_empty_lexeme(TokenKind::Error, 0..0);

        // Create the parser
        let mut parser = Self {
            ast: Ast::new(),
            context_stack: ContextStack::new(),
            current: default_token.clone(),
            diagnostics,
            file_id,
            indent_stack: vec![0],
            lexer,
            lookahead_buffer,
            peek: default_token,
            source,
            source_manager,
        };

        // Initialize current and peek tokens
        parser.skip();
        parser.skip();

        parser
    }

    /// Advance to the next token and return the current token.
    ///
    /// Buffered tokens have already forwarded their lexer diagnostics.
    fn advance(&mut self) -> Token<'src> {
        // Save the current token
        let previous = mem::replace(&mut self.current, self.peek.clone());

        self.peek = self.lookahead_buffer.pop_front().unwrap_or_else(|| self.read_token());

        previous
    }

    /// Allocate an AST node
    pub fn alloc_node(&mut self, kind: NodeKind, data: AnyNode, span: Span) -> NodeId {
        self.ast.alloc_node(kind, data, span)
    }

    /// Get access to the AST arena
    #[inline]
    #[must_use]
    pub const fn ast(&self) -> &Ast {
        &self.ast
    }

    /// Get mutable access to the AST arena
    #[inline]
    pub const fn ast_mut(&mut self) -> &mut Ast {
        &mut self.ast
    }

    /// Check if the current token is of the specified kind
    #[inline]
    #[must_use]
    pub fn check(&self, kind: TokenKind) -> bool {
        self.current_token().kind() == &kind
    }

    /// Returns the lexer's current column number.
    #[must_use]
    pub const fn column(&self) -> usize {
        self.lexer.column()
    }

    /// Consume the current token if it matches the expected kind
    ///
    /// This is similar to [`expect()`](Self::expect) but returns the consumed token instead of `()`.
    /// Use this when you need access to the token's lexeme or span after consuming it.
    ///
    /// ## Errors
    ///
    /// Returns an error if the current token doesn't match the expected kind.
    pub fn consume(&mut self, kind: TokenKind) -> ParseResult<Token<'src>> {
        if self.check(kind) { Ok(self.advance()) } else { Err(self.unexpected_token(kind)) }
    }

    /// Look at the current token without consuming it
    /// Create a source span from start and end positions
    #[inline]
    #[must_use]
    pub fn create_source_span(&self, start: usize, end: usize) -> SourceSpan {
        // Use unwrap_or instead of unwrap_or_else to avoid closure allocation
        let start_pos = self
            .source_manager
            .position_from_offset(self.file_id, start)
            .unwrap_or_else(|| Position::new(1, 1, start));
        let end_pos = self
            .source_manager
            .position_from_offset(self.file_id, end)
            .unwrap_or_else(|| Position::new(1, 1, end));

        SourceSpan::new(start_pos, end_pos, self.file_id)
    }

    #[inline]
    #[must_use]
    pub const fn current_token(&self) -> &Token<'src> {
        &self.current
    }

    /// Returns a reference to the parser's diagnostic reporter.
    ///
    /// Useful for downstream tools (LSP, REPL) that want to enumerate or display
    /// diagnostics produced during parsing without taking ownership of the parser.
    #[inline]
    #[must_use]
    pub const fn diagnostics(&self) -> &DiagnosticReporter {
        &self.diagnostics
    }

    /// Report an error with the given message
    #[must_use]
    pub fn error(&self, message: &str) -> ParseError {
        let span = self.create_source_span(self.current.span.start, self.current.span.end);

        ParseError::invalid_syntax(message, span)
    }

    /// Create a diagnostic error with recovery information
    #[must_use]
    pub fn error_with_recovery(&self, message: &str, expected_tokens: &[TokenKind]) -> ParseError {
        // If there are expected tokens, include them in the error message
        if !expected_tokens.is_empty() {
            let expected_str =
                expected_tokens.iter().map(|t| format!("{t}")).collect::<Vec<_>>().join(", ");

            // Create enhanced error message including the expected tokens
            let enhanced_message = format!("{message} (expected one of: {expected_str})");

            return self.error(&enhanced_message);
        }

        // Otherwise, just return a regular error
        self.error(message)
    }

    /// Consume the current token if it matches the expected kind
    ///
    /// This is similar to [`consume()`](Self::consume) but doesn't return the token.
    /// Use this when you need to verify and skip a token without using its contents.
    ///
    /// ## Errors
    ///
    /// Returns an error if the current token doesn't match the expected kind.
    pub fn expect(&mut self, kind: TokenKind) -> ParseResult<()> {
        if self.check(kind) {
            self.skip();

            Ok(())
        } else {
            Err(self.unexpected_token(kind))
        }
    }

    /// Consume a simple statement separator, leaving EOF and dedents for their owners.
    ///
    /// ## Errors
    ///
    /// Reject adjacent statements without a separator and compound statements after `;`.
    pub fn expect_statement_end(&mut self) -> ParseResult<()> {
        match self.current.kind {
            TokenKind::Dedent | TokenKind::EndOfFile => Ok(()),
            TokenKind::Newline => {
                self.skip();

                Ok(())
            }
            TokenKind::Semicolon => {
                self.skip();

                if self.matches(&[
                    TokenKind::Async,
                    TokenKind::At,
                    TokenKind::Class,
                    TokenKind::Def,
                    TokenKind::For,
                    TokenKind::If,
                    TokenKind::Match,
                    TokenKind::Semicolon,
                    TokenKind::Try,
                    TokenKind::While,
                    TokenKind::With,
                ]) {
                    return Err(self.error("Expected a simple statement or end of line after ';'"));
                }

                Ok(())
            }
            TokenKind::Error => Err(self.invalid_token_error()),
            _ => Err(self.error("Expected newline or semicolon after statement")),
        }
    }

    /// Find the next valid expression token during error recovery
    ///
    /// This is a fine-grained error recovery mechanism specifically for expressions.
    /// It searches for any token in the provided list that could potentially continue
    /// parsing an expression. It has a limited lookahead to prevent excessive searching.
    ///
    /// Returns the token found (if any) to allow creating appropriate recovery nodes.
    pub fn find_next_valid_expression_token(
        &mut self,
        valid_tokens: &[TokenKind],
    ) -> Option<Token<'src>> {
        if valid_tokens.contains(&self.current.kind) {
            return Some(self.current.clone());
        }

        if valid_tokens.contains(&self.peek.kind) {
            self.skip();

            return Some(self.current.clone());
        }

        // If we didn't find a sync token within the limit, just advance one token
        // to avoid getting stuck in an infinite loop
        self.skip();

        None
    }

    /// Safely get the span of a node by its ID
    ///
    /// This is a helper method to replace `.get_node().unwrap()` patterns throughout the parser.
    /// It returns a `ParseError` if the node ID is invalid, which should never happen in correct
    /// code.
    ///
    /// ## Errors
    ///
    /// Returns a `ParseError` with an internal error message if the node ID is invalid.
    pub fn get_node_span(&self, node_id: NodeId) -> ParseResult<Span> {
        self.ast
            .get_node(node_id)
            .ok_or_else(|| {
                self.error(&format!("Internal error: invalid node ID {}", node_id.index()))
            })
            .map(|node| node.span)
    }

    pub(crate) fn invalid_token_error(&self) -> ParseError {
        let span = self.create_source_span(self.current.span.start, self.current.span.end);

        ParseError::lexical_error(format!("Invalid token: '{}'", self.current.lexeme), span)
    }

    /// Returns the lexer's current line number.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.lexer.line()
    }

    /// Match the current token against a set of kinds
    #[inline]
    #[must_use]
    pub fn matches(&self, kinds: &[TokenKind]) -> bool {
        kinds.contains(self.current_token().kind())
    }

    /// Parse a grammar production by type.
    ///
    /// ## Errors
    ///
    /// Returns a parse error when the token stream does not match the requested production.
    #[inline]
    pub fn parse<T: Parse>(&mut self) -> ParseResult<NodeId> {
        T::parse(self)
    }

    /// Parse a bounded token stream in file coordinates. Only the cursor and syntax context
    /// are local to the field; its nodes, symbols and diagnostics belong to the enclosing parse.
    pub(crate) fn parse_field_tokens(
        &mut self,
        tokens: collections::VecDeque<Token<'src>>,
        end: usize,
    ) -> ParseResult<NodeId> {
        // The buffered field ends at its closing brace, not at the end of the file.
        let mut field = Self::with_input(
            &self.source[..end],
            self.source_manager.clone(),
            Lexer::new("", self.file_id),
            tokens,
        );

        mem::swap(&mut field.ast, &mut self.ast);
        mem::swap(&mut field.diagnostics, &mut self.diagnostics);

        // Restore ownership before propagating any error, even for a nested field.
        let result = field.parse_expression();

        mem::swap(&mut field.ast, &mut self.ast);
        mem::swap(&mut field.diagnostics, &mut self.diagnostics);

        let id = result?;

        if !field.check(TokenKind::EndOfFile) {
            return Err(field.error(match field.current.kind {
                TokenKind::Exclamation | TokenKind::Colon => {
                    "String conversions and format specifications are not supported"
                }
                _ => "Unexpected token after interpolation expression",
            }));
        }

        Ok(id)
    }

    /// Look ahead n tokens without consuming them
    ///
    /// Returns a reference to the token at position n ahead of the current token:
    /// - n=0 returns the current token
    /// - n=1 returns the peek token
    /// - n=2+ fetches additional tokens from the lexer and caches them
    ///
    /// The lookahead buffer is automatically maintained and cleared as tokens are consumed.
    pub fn peek_nth(&mut self, n: usize) -> Option<&Token<'src>> {
        match n {
            0 => Some(&self.current),
            1 => Some(&self.peek),
            _ => {
                // Calculate how many additional tokens we need
                let buffer_index = n - 2;

                // Fill the buffer up to the requested position
                while self.lookahead_buffer.len() <= buffer_index {
                    let token = self.read_token();

                    self.lookahead_buffer.push_back(token);
                }

                self.lookahead_buffer.get(buffer_index)
            }
        }
    }

    /// Look at the next token without consuming it
    #[inline]
    #[must_use]
    pub const fn peek_token(&self) -> &Token<'src> {
        &self.peek
    }

    /// Drain lexer diagnostics at the point of reading, including speculative lookahead.
    /// The lexer also returns `None` on invalid input, which must not end a module early.
    fn read_token(&mut self) -> Token<'src> {
        let mut token = self.lexer.next();

        for error in self.lexer.take_errors() {
            let LexError::InvalidToken { line, column, .. } = error else {
                self.diagnostics.add_diagnostic(error.into());

                continue;
            };
            let end = self.lexer.byte_offset();
            let start = self
                .source_manager
                .get_file(self.file_id)
                .and_then(|file| file.line_starts.get(line - 1))
                .map(|offset| offset + column - 1)
                .filter(|&start| start < end && self.source.is_char_boundary(start))
                .unwrap_or_else(|| {
                    self.source[..end].char_indices().next_back().map_or(0, |(start, _)| start)
                });
            let mut diagnostic = Diagnostic::from(error);

            diagnostic.span = self.create_source_span(start, end);
            self.diagnostics.add_diagnostic(diagnostic);
            token = Some(Token::new(TokenKind::Error, &self.source[start..end], start..end));
        }

        for warning in self.lexer.take_warnings() {
            self.diagnostics.add_diagnostic(warning.into());
        }

        token.unwrap_or_else(|| {
            Token::with_empty_lexeme(TokenKind::EndOfFile, self.source.len()..self.source.len())
        })
    }

    /// Report an error to the diagnostic reporter
    pub fn report_error(&mut self, error: ParseError) {
        // Add the error to the diagnostic reporter
        self.diagnostics.add_diagnostic(error.into());
    }

    /// Sets the parent of a node without returning the result
    ///
    /// This is a convenience wrapper around `ast.set_parent()` for cases
    /// where you don't need to check if the operation succeeded.
    #[inline]
    pub fn set_parent(&mut self, child: NodeId, parent: NodeId) {
        let _ = self.ast.set_parent(child, parent);
    }

    /// Skip the current token without returning it
    ///
    /// This is a convenience method for cases where you need to advance
    /// but don't care about the token being consumed.
    #[inline]
    pub(crate) fn skip(&mut self) {
        let _ = self.advance();
    }

    /// Skip the current token without returning it
    /// if it matches one of the expected kinds
    ///
    /// This is a convenience method for cases where you need to conditionally
    /// advance and don't care about the token being consumed.
    #[inline]
    pub fn skip_if(&mut self, kinds: &[TokenKind]) {
        if self.matches(kinds) {
            self.skip();
        }
    }

    /// Skip over any consecutive newline tokens
    ///
    /// This is a utility method to consume blank lines in contexts where they
    /// should be ignored, such as:
    /// - Between the colon and Indent token when starting a block
    /// - Between statements at the same indentation level
    /// - After certain keywords that allow blank lines before their body
    ///
    /// This method does not affect the parser state beyond consuming Newline tokens.
    pub fn skip_newlines(&mut self) {
        while self.check(TokenKind::Newline) {
            self.skip();
        }
    }

    /// Skip over consecutive tokens that match any of the specified kinds
    ///
    /// This is a utility method to consume multiple consecutive tokens of specific types.
    /// It continues skipping as long as the current token matches any kind in the provided slice.
    ///
    /// Common use cases:
    /// - Skipping stray indent/dedent tokens during indentation transitions
    /// - Consuming multiple separator tokens
    /// - Cleaning up whitespace-related tokens
    ///
    /// This method does not affect the parser state beyond consuming matching tokens.
    pub fn skip_while(&mut self, kinds: &[TokenKind]) {
        while self.matches(kinds) {
            self.skip();
        }
    }

    /// Synchronizes the parser after encountering an error.
    ///
    /// This method skips tokens until it finds a token that could reasonably
    /// be the start of a new statement, like a newline, semicolon, or keyword.
    /// It's primarily used for coarse-grained error recovery at the statement level.
    pub fn synchronize(&mut self) {
        while !self.check(TokenKind::EndOfFile) {
            // Statements typically end with a newline or semicolon
            // Declarations and blocks can serve as synchronization points
            if self.matches(&[
                TokenKind::Class,
                TokenKind::Def,
                TokenKind::For,
                TokenKind::If,
                TokenKind::Newline,
                TokenKind::Return,
                TokenKind::Semicolon,
                TokenKind::While,
            ]) {
                self.skip();
            }
        }
    }

    /// Create an unexpected token error
    #[must_use]
    pub fn unexpected_token(&self, expected: TokenKind) -> ParseError {
        if self.check(TokenKind::Error) {
            return self.invalid_token_error();
        }

        let span = self.create_source_span(self.current.span.start, self.current.span.end);

        // Create a token that doesn't have a lifetime tied to 'src
        let token_kind = self.current.kind;
        let token_span = self.current.span.clone();
        let token = Token::with_empty_lexeme(token_kind, token_span);

        // Create a builder and construct the error
        ParseErrorBuilder::new().token(token).expected(expected).span(span).build()
    }

    /// Report an escape that retains a value but is discouraged by the language reference.
    pub(crate) fn warn_escape(&mut self, message: &str, start: usize, end: usize) {
        let span = self.create_source_span(start, end);

        self.diagnostics.warning(message.to_owned(), span);
    }

    /// Convert a token's span to a source span
    #[inline]
    #[must_use]
    pub const fn token_to_span(token: &Token<'src>) -> Span {
        Span::new(token.span.start, token.span.end)
    }
}
