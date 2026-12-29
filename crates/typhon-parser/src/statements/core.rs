//! Statement parsing entry points (`parse_statement`, `parse_block`, `parse_statement_list`,
//! `parse_variable_declaration`).

use typhon_ast::declarations::{ClassDecl, FunctionDecl, TypeDecl, VariableDecl};
use typhon_ast::modules::{FromImportStmt, ImportStmt};
use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::patterns::MatchStmt;
use typhon_ast::statements::{
    AssertStmt,
    AssignmentStmt,
    AsyncForStmt,
    AsyncWithStmt,
    AugmentedAssignmentStmt,
    BreakStmt,
    ContinueStmt,
    DeleteStmt,
    ExpressionStmt,
    ForStmt,
    GlobalStmt,
    IfStmt,
    NonlocalStmt,
    PassStmt,
    RaiseStmt,
    ReturnStmt,
    TryStmt,
    WhileStmt,
    WithStmt,
};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};
impl Parser<'_> {
    /// Parse a block of statements.
    ///
    /// A block starts with a colon, then a newline, then an indented block of statements.
    /// Used in function bodies, class bodies, if/while/for blocks, etc.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// block: ":" NEWLINE INDENT statement+ DEDENT
    /// ```
    ///
    /// ## Examples
    ///
    /// Function body:
    ///
    /// ```python
    /// def foo():
    ///     x = 1
    ///     return x
    /// ```
    ///
    /// If statement body:
    ///
    /// ```python
    /// if condition:
    ///     do_something()
    ///     do_more()
    /// ```
    ///
    /// Class body:
    ///
    /// ```python
    /// class MyClass:
    ///     def __init__(self):
    ///         self.value = 0
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The colon (`:`) is missing
    /// - The newline after the colon is missing
    /// - The indent token is missing (block must be indented)
    /// - Any statement in the block fails to parse
    pub fn parse_block(&mut self) -> ParseResult<Vec<NodeID>> {
        // Expect a colon to start the block
        self.expect(TokenKind::Colon)?;

        // Expect a newline after the colon
        self.expect(TokenKind::Newline)?;

        // Skip any blank lines (additional newlines) before the indent
        self.skip_newlines();

        // Expect an indent to start the block
        if !self.check(TokenKind::Indent) {
            return Err(self.unexpected_token(TokenKind::Indent));
        }

        self.handle_indentation()?;

        // Parse the block's statements
        let statements = self.parse_statement_list()?;

        Ok(statements)
    }

    /// Parse a statement.
    ///
    /// This is the main entry point for parsing a statement. It dispatches to
    /// specific statement parsers based on the current token.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// statement: simple_stmt | compound_stmt | declaration
    /// simple_stmt: expression_stmt | assignment | import | assert | del | pass | return | raise | break | continue | global | nonlocal
    /// compound_stmt: if_stmt | while_stmt | for_stmt | try_stmt | with_stmt | match_stmt | function_def | class_def
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple statement:
    ///
    /// ```python
    /// x = 42
    /// ```
    ///
    /// Compound statement:
    ///
    /// ```python
    /// if x > 0:
    ///     print("positive")
    /// ```
    ///
    /// Declaration:
    ///
    /// ```python
    /// def foo():
    ///     pass
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The statement syntax is invalid
    /// - An unexpected token is encountered
    /// - Required tokens (like `:`, `=`, keywords) are missing
    /// - Indentation is incorrect
    pub fn parse_statement(&mut self) -> ParseResult<NodeID> {
        // Check for indentation changes
        self.handle_indentation()?;

        // Skip any leading newlines (e.g., from comment-only lines)
        self.skip_newlines();

        // Skip any stray indent/dedent tokens that might appear due to indentation tracking issues
        // This can happen when transitioning between different indentation contexts
        self.skip_while(&[TokenKind::Indent, TokenKind::Dedent]);

        let token_kind = self.current_token().kind;

        // Parse the statement based on the current token
        match token_kind {
            // Declarations (can appear as statements in Python)
            TokenKind::At => {
                let decl = self.parse_declaration()?;

                // After parsing a declaration as a statement, consume any dedent tokens
                // that close the declaration's body (e.g., function body, class body)
                self.skip_while(&[TokenKind::Dedent]);

                Ok(decl)
            }

            // Import statements
            TokenKind::From => self.parse::<FromImportStmt>(),
            TokenKind::Import => self.parse::<ImportStmt>(),

            // Simple statements
            TokenKind::Assert => self.parse::<AssertStmt>(),
            TokenKind::Del => self.parse::<DeleteStmt>(),
            TokenKind::Global => self.parse::<GlobalStmt>(),
            TokenKind::Nonlocal => self.parse::<NonlocalStmt>(),
            TokenKind::Pass => self.parse::<PassStmt>(),

            // Control flow statements
            TokenKind::If => self.parse::<IfStmt>(),
            TokenKind::Match => self.parse::<MatchStmt>(),
            TokenKind::While => self.parse::<WhileStmt>(),
            TokenKind::For => self.parse::<ForStmt>(),
            TokenKind::With => self.parse::<WithStmt>(),
            TokenKind::Try => self.parse::<TryStmt>(),
            TokenKind::Return => self.parse::<ReturnStmt>(),
            TokenKind::Raise => self.parse::<RaiseStmt>(),
            TokenKind::Break => self.parse::<BreakStmt>(),
            TokenKind::Continue => self.parse::<ContinueStmt>(),
            TokenKind::Async if self.peek_token().kind == TokenKind::For => {
                self.parse::<AsyncForStmt>()
            }
            TokenKind::Async if self.peek_token().kind == TokenKind::With => {
                self.parse::<AsyncWithStmt>()
            }
            TokenKind::Async if self.peek_token().kind == TokenKind::Def => {
                // Parse async function declaration - it returns a NodeID
                let decl = self.parse::<FunctionDecl>()?;

                // After parsing a declaration as a statement, consume any dedent tokens
                // that close the declaration's body (e.g., function body, class body)
                self.skip_while(&[TokenKind::Dedent]);

                Ok(decl)
            }

            TokenKind::Class => {
                let decl = self.parse::<ClassDecl>()?;

                // After parsing a declaration as a statement, consume any dedent tokens
                // that close the declaration's body (e.g., function body, class body)
                self.skip_while(&[TokenKind::Dedent]);

                Ok(decl)
            }

            TokenKind::Def => {
                let decl = self.parse::<FunctionDecl>()?;

                // After parsing a declaration as a statement, consume any dedent tokens
                // that close the declaration's body (e.g., function body, class body)
                self.skip_while(&[TokenKind::Dedent]);

                Ok(decl)
            }

            TokenKind::Type => {
                let decl = self.parse::<TypeDecl>()?;

                // Type declarations don't have bodies, so no dedent to consume

                Ok(decl)
            }

            // Variable declarations with type annotations (e.g., `name: type = value`)
            _ if self.is_variable_declaration() => self.parse::<VariableDecl>(),
            // Annotated assignment statements (e.g., `self.x: type = value`)
            _ if self.is_annotated_assignment() => self.parse::<AssignmentStmt>(),
            // Assignment statements
            // Look ahead for an equals sign to detect assignment
            _ if self.is_assignment() => self.parse::<AssignmentStmt>(),
            // Look ahead for augmented assignment operators
            _ if self.is_augmented_assignment() => self.parse::<AugmentedAssignmentStmt>(),

            // Expression statements (default case)
            _ => self.parse::<ExpressionStmt>(),
        }
    }

    /// Parse a list of statements (a block)
    ///
    /// This parses statements until a dedent or end of file is reached.
    /// It tracks indentation to properly handle Python's block structure.
    ///
    /// ## Errors
    ///
    /// Returns a `ParseError` if:
    ///
    /// - Any statement in the list fails to parse
    /// - Indentation is inconsistent or incorrect
    /// - An unexpected token prevents parsing a statement
    pub fn parse_statement_list(&mut self) -> ParseResult<Vec<NodeID>> {
        let mut statements = vec![];

        // Track the indentation level when we start
        let start_indent = self.context_stack.current_indent_level();

        // Continue parsing statements until we reach a dedent or EOF
        while !self.check(TokenKind::EndOfFile) {
            // Check if we've reached the end of the block (dedent)
            let transition = if self.check(TokenKind::Dedent) {
                self.resume_after_dedent(start_indent)?
            } else {
                None
            };

            if transition == Some(true) {
                continue;
            }

            if transition == Some(false) {
                break;
            }

            // Parse a statement and add it to the list
            let stmt = self.parse_statement()?;

            statements.push(stmt);

            // Skip newlines between statements
            self.skip_newlines();
        }

        Ok(statements)
    }

    /// Process a dedent transition, including a blank-line re-indent inside the current block.
    fn resume_after_dedent(&mut self, start_indent: usize) -> ParseResult<Option<bool>> {
        self.handle_indentation()?;
        self.skip_newlines();

        if self.check(TokenKind::Indent) {
            self.handle_indentation()?;

            if self.context_stack.current_indent_level() >= start_indent {
                return Ok(Some(true));
            }
        }

        if self.context_stack.current_indent_level() <= start_indent {
            return Ok(Some(false));
        }

        Ok(None)
    }
}

impl Parse for VariableDecl {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let name = if parser.check(TokenKind::Identifier) {
            parser.ast.intern(parser.current_token().lexeme)
        } else {
            return Err(parser.error("Expected variable name"));
        };

        parser.skip();

        parser.expect(TokenKind::Colon)?;

        parser.context_stack.push(Context::new(
            ContextType::TypeAnnotation,
            None,
            parser.context_stack.current_indent_level(),
        ));

        let type_annotation = parser.parse_expression()?;

        drop(parser.context_stack.pop());

        let value = if parser.check(TokenKind::Assign) {
            parser.skip();

            Some(parser.parse_expression()?)
        } else {
            None
        };
        let end_pos = match value {
            Some(val) => parser.get_node_span(val)?.end,
            None => parser.get_node_span(type_annotation)?.end,
        };
        let span = Span::new(start_pos, end_pos);
        let mut var_decl = Self::new(name);

        var_decl = var_decl.with_type(type_annotation);

        if let Some(val) = value {
            var_decl = var_decl.with_value(val);
        }

        let node_id =
            parser.ast.alloc_node(NodeKind::Declaration, AnyNode::VariableDecl(var_decl), span);

        parser.set_parent(type_annotation, node_id);

        if let Some(val) = value {
            parser.set_parent(val, node_id);
        }

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}
