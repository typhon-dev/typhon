//! Import statement parsing.

use typhon_ast::nodes::{AnyNode, FromImportStmt, ImportStmt, NodeID, NodeKind};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parser<'_> {
    /// Parse a dotted name (e.g. `module.submodule.name`).
    fn parse_dotted_name(&mut self) -> ParseResult<Vec<typhon_ast::symbols::SymbolID>> {
        let mut parts = Vec::new();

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

    /// Parse a comma-separated list of import names with optional aliases.
    fn parse_import_names(
        &mut self,
    ) -> ParseResult<Vec<(typhon_ast::symbols::SymbolID, Option<typhon_ast::symbols::SymbolID>)>>
    {
        let mut names = Vec::new();

        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(self.error("Expected identifier in import statement"));
        }

        loop {
            let name = self.ast.intern(self.current_token().lexeme);

            self.skip();

            let alias = if self.check(TokenKind::As) {
                self.skip();

                if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
                    return Err(self.error("Expected identifier after 'as'"));
                }

                let alias_name = self.ast.intern(self.current_token().lexeme);

                self.skip();

                Some(alias_name)
            } else {
                None
            };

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

impl Parse for FromImportStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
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

        if !has_parens {
            parser.expect_statement_end()?;
        }

        Ok(node_id)
    }
}

impl Parse for ImportStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        parser.skip();
        let module_parts = parser.parse_dotted_name()?;

        let alias = if parser.check(TokenKind::As) {
            parser.skip();

            if !parser.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
                return Err(parser.error("Expected identifier after 'as'"));
            }

            let alias_name = parser.ast.intern(parser.current_token().lexeme);
            parser.skip();

            Some(alias_name)
        } else {
            None
        };

        let end_pos = parser.current_token().span.start;
        let span = Span::new(start_pos, end_pos);
        let import_stmt = Self::new(module_parts, alias);

        let stmt_node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ImportStmt(import_stmt), span);

        parser.expect_statement_end()?;

        Ok(stmt_node_id)
    }
}
