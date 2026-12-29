//! Module parsing.

use std::{fs, path, sync};

use typhon_ast::ast::AST;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::{SourceManager, Span};

use crate::context::{Context, ContextType};
use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};
impl Parse for Module {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        parser.context_stack.push(Context::new(ContextType::Global, None, 0));

        let mut statements = vec![];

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
            || path::PathBuf::from("unnamed_module"),
            |file| file.path.clone().unwrap_or_else(|| path::PathBuf::from("unnamed_module")),
        );
        let module_name = path::Path::new(&file_path)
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

impl Parser<'_> {
    /// Parse a module from the current token stream.
    ///
    /// This is a convenience wrapper around the typed parse API for common
    /// file-level parser consumers such as the CLI, LSP, and tests.
    ///
    /// ## Errors
    ///
    /// Returns a parse error if the source does not form a valid module.
    pub fn parse_module(&mut self) -> ParseResult<NodeID> {
        self.parse::<Module>()
    }

    /// Parse a module from a file.
    ///
    /// This is a convenience function to parse a module directly from a file path.
    ///
    /// ## Errors
    ///
    /// This function will return a `ParserError` if the file cannot be read or parsed.
    pub fn parse_module_from_file(file_path: &str) -> ParseResult<(AST, NodeID)> {
        let source = fs::read_to_string(file_path).map_err(|error| {
            ParseError::other(format!("Failed to read file '{file_path}': {error}"))
        })?;
        let mut source_manager = SourceManager::new();
        let file_id = source_manager.add_file(file_path.to_string(), source.clone());
        let source_manager = sync::Arc::new(source_manager);
        let mut parser = Parser::new(&source, file_id, source_manager);
        let module_id = parser.parse::<Module>()?;

        Ok((parser.ast, module_id))
    }
}
