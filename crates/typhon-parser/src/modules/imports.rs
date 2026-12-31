//! Import statement parsing.

use typhon_ast::modules::{FromImportStmt, ImportStmt};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::symbols::SymbolId;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for FromImportStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span().start;

        parser.skip();

        let mut level = 0;

        while parser.check(TokenKind::Dot) {
            parser.skip();
            level += 1;
        }

        let module_parts = parser.parse_dotted_name()?;

        parser.expect(TokenKind::Import)?;

        let has_parens = if parser.check(TokenKind::LeftParen) {
            parser.skip();

            true
        } else {
            false
        };
        let names = if parser.check(TokenKind::Star) {
            if has_parens {
                return Err(parser.error("A wildcard import cannot be parenthesized"));
            }

            parser.skip();

            vec![(parser.ast.intern("*"), None)]
        } else {
            parser.parse_import_names()?
        };

        if has_parens {
            parser.expect(TokenKind::RightParen)?;
        }

        let end_pos = parser.current_token().span.start;
        let span = Span::new(start_pos, end_pos);
        let from_import = Self::new(module_parts, names, level);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::FromImportStmt(from_import), span);

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for ImportStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;

        parser.skip();

        let module_parts = parser.parse_dotted_name()?;
        let alias = parser.parse_import_alias()?;
        let end_pos = parser.current_token().span.start;
        let span = Span::new(start_pos, end_pos);
        let import_stmt = Self::new(module_parts, alias);
        let stmt_node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ImportStmt(import_stmt), span);

        parser.expect_statement_end()?;

        Ok(stmt_node_id)
    }
}

impl Parser<'_> {
    /// Parse a dotted name (e.g. `module.submodule.name`).
    fn parse_dotted_name(&mut self) -> ParseResult<Vec<SymbolId>> {
        let mut parts = vec![];

        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(self.error("Expected identifier in import statement"));
        }

        parts.push(self.ast.intern(self.current_token().lexeme));
        self.skip();

        while self.check(TokenKind::Dot) {
            self.skip();

            if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
                return Err(self.error("Expected identifier after '.' in import statement"));
            }

            parts.push(self.ast.intern(self.current_token().lexeme));
            self.skip();
        }

        Ok(parts)
    }

    /// Parse an optional import alias without changing its identifier validation.
    fn parse_import_alias(&mut self) -> ParseResult<Option<SymbolId>> {
        if !self.check(TokenKind::As) {
            return Ok(None);
        }

        self.skip();

        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(self.error("Expected identifier after 'as'"));
        }

        let alias_name = self.ast.intern(self.current_token().lexeme);

        self.skip();

        Ok(Some(alias_name))
    }

    /// Parse a comma-separated list of import names with optional aliases.
    fn parse_import_names(&mut self) -> ParseResult<Vec<(SymbolId, Option<SymbolId>)>> {
        let mut names = vec![];

        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(self.error("Expected identifier in import statement"));
        }

        loop {
            let name = self.ast.intern(self.current_token().lexeme);

            self.skip();

            let alias = self.parse_import_alias()?;

            names.push((name, alias));

            if !self.check(TokenKind::Comma) {
                break;
            }

            self.skip();

            if self.check(TokenKind::RightParen) {
                break;
            }

            if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
                return Err(self.error("Expected identifier after ',' in import statement"));
            }
        }

        Ok(names)
    }
}
