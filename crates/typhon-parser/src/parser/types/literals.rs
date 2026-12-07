//! Literal type parsing.

use typhon_ast::nodes::{AnyNode, LiteralType, NodeID, NodeKind};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for LiteralType {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_span = parser.token_to_span(&parser.current);

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' after 'Literal'"));
        }

        parser.skip();

        let mut value_ids = Vec::new();

        if !parser.check(TokenKind::RightBracket) {
            let value_id = parser.parse_expression()?;

            value_ids.push(value_id);

            while parser.check(TokenKind::Comma) {
                parser.skip();

                if parser.check(TokenKind::RightBracket) {
                    break;
                }

                let value_id = parser.parse_expression()?;

                value_ids.push(value_id);
            }
        }

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close Literal type"));
        }

        parser.skip();

        let end_span = parser.token_to_span(&parser.current);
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
