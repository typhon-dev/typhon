//! Callable type parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::types::CallableType;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for CallableType {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_span = Parser::token_to_span(&parser.current);

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' after 'Callable'"));
        }

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' for parameter list in Callable type"));
        }

        parser.skip();

        let mut param_ids = vec![];

        if !parser.check(TokenKind::RightBracket) {
            let param_id = parser.parse_type_expression()?;

            param_ids.push(param_id);

            while parser.check(TokenKind::Comma) {
                parser.skip();

                let param_id = parser.parse_type_expression()?;

                param_ids.push(param_id);
            }
        }

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close parameter list in Callable type"));
        }

        parser.skip();

        if !parser.check(TokenKind::Comma) {
            return Err(parser.error("Expected ',' after parameter list in Callable type"));
        }

        parser.skip();

        let return_type_id = parser.parse_type_expression()?;

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close Callable type"));
        }

        parser.skip();

        let end_span = Parser::token_to_span(&parser.current);
        let span = Span::new(start_span.start, end_span.end);
        let function_type = Self::new(param_ids.clone(), return_type_id);
        let node_id =
            parser.ast.alloc_node(NodeKind::Type, AnyNode::CallableType(function_type), span);

        for param_id in &param_ids {
            parser.set_parent(*param_id, node_id);
        }

        parser.set_parent(return_type_id, node_id);

        Ok(node_id)
    }
}
