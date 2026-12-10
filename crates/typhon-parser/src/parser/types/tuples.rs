//! Tuple type parsing.

use typhon_ast::nodes::{AnyNode, NodeID, NodeKind, TupleType};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Parse a tuple type (e.g. `tuple[int, str, float]`).
    pub(super) fn parse_tuple_type(&mut self, base_id: NodeID) -> ParseResult<NodeID> {
        self.skip();

        let base_span = self.get_node_span(base_id)?;
        let mut element_type_ids = Vec::new();

        if !self.check(TokenKind::RightBracket) {
            let element_id = self.parse_type_expression()?;

            element_type_ids.push(element_id);

            while self.check(TokenKind::Comma) {
                self.skip();

                if self.check(TokenKind::RightBracket) {
                    break;
                }

                let element_id = self.parse_type_expression()?;

                element_type_ids.push(element_id);
            }
        }

        if !self.check(TokenKind::RightBracket) {
            return Err(self.error("Expected ']' to close tuple type"));
        }

        self.skip();

        let end_span = self.token_to_span(&self.current);
        let span = Span::new(base_span.start, end_span.end);
        let tuple_type = TupleType::new(element_type_ids.clone());
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::TupleType(tuple_type), span);

        for element_id in &element_type_ids {
            self.set_parent(*element_id, node_id);
        }

        Ok(node_id)
    }
}
