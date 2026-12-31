//! Yield expression parsing.

use typhon_ast::expressions::{YieldExpr, YieldFromExpr};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for YieldExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span().start;

        parser.skip();

        if parser.check(TokenKind::From) {
            return parser.parse::<YieldFromExpr>();
        }

        let value = if [
            TokenKind::Newline,
            TokenKind::Semicolon,
            TokenKind::RightParen,
            TokenKind::RightBracket,
            TokenKind::RightBrace,
            TokenKind::Colon,
            TokenKind::Comma,
        ]
        .contains(parser.current_token().kind())
        {
            None
        } else {
            Some(parser.parse_expression()?)
        };
        let end = match &value {
            Some(expr_id) => parser
                .ast
                .get_node(*expr_id)
                .map_or_else(|| parser.current_token().span().end, |node| node.span.end),
            None => parser.current_token().span().end,
        };
        let span = Span::new(start, end);
        let yield_expr = Self::new(value);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::YieldExpr(yield_expr), span);

        Ok(node_id)
    }
}

impl Parse for YieldFromExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span().start;

        parser.expect(TokenKind::From)?;

        let expr = parser.parse_expression()?;
        let end = parser
            .ast
            .get_node(expr)
            .map_or_else(|| parser.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let yield_from = Self::new(expr);
        let node_id =
            parser.alloc_node(NodeKind::Expression, AnyNode::YieldFromExpr(yield_from), span);

        Ok(node_id)
    }
}
