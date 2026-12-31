//! Variable expression parsing.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for VariableExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        if parser.current_token().kind() != &TokenKind::Identifier {
            let span = parser.current_token().span().clone();

            return Err(ParseErrorBuilder::new()
                .message(format!("Expected identifier, got {:?}", parser.current_token().kind()))
                .span(parser.create_source_span(span.start, span.end))
                .build());
        }

        let name = parser.ast.intern(parser.current_token().lexeme());
        let start = parser.current_token().span().start;
        let end = parser.current_token().span().end;
        let span = Span::new(start, end);

        parser.skip();

        let variable = Self::new(name);
        let node_id =
            parser.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(variable), span);

        Ok(node_id)
    }
}
