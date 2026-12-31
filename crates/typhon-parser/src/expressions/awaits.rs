//! Await expression parsing.

use typhon_ast::expressions::AwaitExpr;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for AwaitExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span().start;

        parser.skip();

        let value = parser.parse_primary()?;
        let end = parser
            .ast
            .get_node(value)
            .map_or_else(|| parser.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let await_expr = Self::new(value);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::AwaitExpr(await_expr), span);

        parser.set_parent(value, node_id);

        Ok(node_id)
    }
}
