//! Union type parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::types::UnionType;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Parse a union type (e.g. int | str).
    pub(super) fn parse_union_type(&mut self, first_type_id: NodeId) -> ParseResult<NodeId> {
        let first_span = self.get_node_span(first_type_id)?;
        let mut type_ids = vec![first_type_id];

        while self.check(TokenKind::Pipe) {
            self.skip();

            let next_type_id = self.parse_type_expression()?;

            type_ids.push(next_type_id);
        }

        let last_type_id = *type_ids.last().expect("type_ids should not be empty");
        let last_type_span = self.get_node_span(last_type_id)?;
        let span = Span::new(first_span.start, last_type_span.end);
        let union_type = UnionType::new(type_ids.clone());
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::UnionType(union_type), span);

        for type_id in &type_ids {
            self.set_parent(*type_id, node_id);
        }

        Ok(node_id)
    }
}
