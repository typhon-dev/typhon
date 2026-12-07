//! Module parsing for the Typhon programming language.
//!
//! This module handles parsing top-level modules, import statements,
//! and maintains file-level context information.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use typhon_ast::ast::AST;
use typhon_ast::nodes::{AnyNode, FromImportStmt, ImportStmt, Module, NodeID, NodeKind};
use typhon_lexer::TokenKind;
use typhon_source::types::{SourceManager, Span};

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::context::{Context, ContextType};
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

    /// Parse a module from the current token stream.
    ///
    /// This is a convenience wrapper around the typed parse API for common
    /// file-level parser consumers such as the CLI, LSP, and tests.
    ///
    /// ## Errors
    ///
    /// Returns a parse error if the source does not form a valid module.
    pub fn parse_module(&mut self) -> ParseResult<NodeID> { self.parse::<Module>() }

    /// Parse a module from a file.
    ///
    /// This is a convenience function to parse a module directly from a file path.
    ///
    /// ## Errors
    ///
    /// This function will return a `ParserError` if the file cannot be read or parsed.
    pub fn parse_module_from_file(file_path: &str) -> ParseResult<(AST, NodeID)> {
        let source = std::fs::read_to_string(file_path)
            .map_err(|e| ParseError::other(format!("Failed to read file '{file_path}': {e}")))?;

        let mut source_manager = SourceManager::new();
        let file_id = source_manager.add_file(file_path.to_string(), source.clone());
        let source_manager = Arc::new(source_manager);
        let mut parser = Parser::new(&source, file_id, source_manager);
        let module_id = parser.parse::<Module>()?;

        Ok((parser.ast, module_id))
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

impl Parse for Module {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        parser.context_stack.push(Context::new(ContextType::Global, None, 0));

        let mut statements = Vec::new();

        while !parser.check(TokenKind::EndOfFile) {
            parser.skip_newlines();

            if parser.check(TokenKind::EndOfFile) {
                break;
            }

            parser.handle_indentation()?;

            if parser.check(TokenKind::At)
                || parser.check(TokenKind::Def)
                || parser.check(TokenKind::Class)
                || parser.check(TokenKind::Async)
                || (parser.check(TokenKind::Identifier) && parser.current_token().lexeme == "type")
            {
                let decl = parser.parse_declaration()?;
                statements.push(decl);
                parser.skip_while(&[TokenKind::Dedent]);
            } else {
                let stmt = parser.parse_statement()?;
                statements.push(stmt);
            }

            parser.skip_newlines();
        }

        let start_pos = 0;
        let end_pos = parser.source.len();
        let span = Span::new(start_pos, end_pos);

        let file_path = parser.source_manager.get_file(parser.file_id).map_or_else(
            || PathBuf::from("unnamed_module"),
            |file| file.path.clone().unwrap_or_else(|| PathBuf::from("unnamed_module")),
        );

        let module_name = Path::new(&file_path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("unnamed_module");
        let module_name = parser.ast.intern(module_name);

        let ast_module = Self::new(module_name, statements.clone());
        let node_id = parser.ast.alloc_node(NodeKind::Module, AnyNode::Module(ast_module), span);

        for stmt in &statements {
            parser.set_parent(*stmt, node_id);
        }

        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}
