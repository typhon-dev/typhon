//! Literal type parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::types::LiteralType;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for LiteralType {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_span = Parser::token_to_span(&parser.current);

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' after 'Literal'"));
        }

        parser.skip();

        let mut value_ids = vec![];

        while !parser.check(TokenKind::RightBracket) {
            let element = parser.parse_expression()?;

            value_ids.push(element);

            if !parser.check(TokenKind::Comma) {
                break;
            }

            parser.skip();
        }

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close Literal type"));
        }

        parser.skip();

        let end_span = Parser::token_to_span(&parser.current);
        let span = Span::new(start_span.start, end_span.end);
        let literal_type = Self::new(value_ids.clone());
        let node_id =
            parser.ast.alloc_node(NodeKind::Type, AnyNode::LiteralType(literal_type), span);

        for value_id in &value_ids {
            parser.set_parent(*value_id, node_id);
        }

        Ok(node_id)
    }
}
